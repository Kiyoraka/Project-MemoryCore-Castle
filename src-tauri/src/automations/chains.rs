//! Fixed member-authored follow-ups; no output or payload chooses another job.
use super::*;
pub fn validate_policy(j: &Value) -> Result<(), String> {
    for key in ["on_success_run", "on_failure_run"] {
        let v = &j["policy"][key];
        if !v.is_null()
            && v.as_str()
                .is_none_or(|s| s.len() > 320 || s.chars().count() > 80 || s.contains('\0'))
        {
            return Err("Choose a follow-up job name of at most 80 characters.".into());
        }
        if v.as_str()
            .is_some_and(|s| !s.is_empty() && s == j["name"].as_str().unwrap_or(""))
        {
            return Err("A job cannot follow itself.".into());
        }
    }
    Ok(())
}
pub fn payload(mut p: Value, id: u64, cause: &str, job: &Value) -> Value {
    if cause != "chain" {
        p["_chain"] = json!([id]);
        p["_untrusted"] = json!(
            matches!(cause, "message" | "file" | "webhook")
                || matches!(
                    job["triggerKind"].as_str(),
                    Some("message" | "file" | "webhook")
                )
        );
    }
    p
}
pub fn guard(p: &Value, target: u64, job: &Value) -> Result<(), String> {
    let path = p["_chain"].as_array().ok_or("Missing chain origin.")?;
    if path.len() >= 4 || path.contains(&json!(target)) {
        return Err("Follow-up stopped: chain depth or repeated job limit.".into());
    }
    if p["_untrusted"] == true
        && job["action"]["kind"] == "castle"
        && matches!(
            job["action"]["action"].as_str(),
            Some("wake_companion" | "save_diary_prompt")
        )
    {
        return Err(
            "Untrusted triggers cannot reach companion session actions through a chain.".into(),
        );
    }
    Ok(())
}
pub fn next(
    c: &mut Conn,
    j: &Value,
    status: &str,
    p: &Value,
) -> Result<Option<(Value, Value)>, String> {
    let key = if status == "ok" {
        "on_success_run"
    } else if matches!(status, "failed" | "timed_out") {
        "on_failure_run"
    } else {
        return Ok(None);
    };
    let Some(name) = j["policy"][key].as_str().filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    let target = store::list(c)?
        .into_iter()
        .find(|j| j["name"] == name && j["state"] == "active" && j["enabled"] == 1)
        .ok_or("Follow-up job is missing, disabled or awaiting approval.")?;
    guard(
        p,
        target["id"].as_u64().ok_or("Missing follow-up id.")?,
        &target,
    )?;
    let mut p = p.clone();
    p["cause"] = json!("chain");
    p["_chain"]
        .as_array_mut()
        .unwrap()
        .push(target["id"].clone());
    Ok(Some((target, p)))
}
fn record(c: &mut Conn, run: u64, entry: Value) -> Result<(), String> {
    let text: Option<String> = c
        .exec_first("SELECT delivered FROM automation_runs WHERE id=?", (run,))
        .map_err(|_| "Follow-up audit unavailable.")?;
    let mut entries: Vec<Value> = serde_json::from_str(&text.ok_or("Missing parent run.")?)
        .map_err(|_| "Follow-up audit unreadable.")?;
    entries.retain(|e| e["kind"] != "chain");
    entries.push(entry);
    c.exec_drop(
        "UPDATE automation_runs SET delivered=? WHERE id=?",
        (json!(entries).to_string(), run),
    )
    .map_err(|_| "Follow-up audit could not be stored; no new follow-up started.".into())
}
pub fn follow(app: &AppHandle, j: &Value, run: u64, status: &str, p: &Value) {
    let mut target_id = 0;
    let went = (|| {
        let mut c = connection(&app.state::<SettingsStore>())?;
        let Some((target, p)) = next(&mut c, j, status, p)? else {
            return Ok(None);
        };
        target_id = target["id"].as_u64().ok_or("Missing follow-up id.")?;
        record(
            &mut c,
            run,
            json!({"kind":"chain","status":"sending","jobId":target_id}),
        )?;
        drop(c);
        waiting::launch(app, target_id, "chain", p, &target, waiting::Told::Parent(run, target_id), None).map(Some)
    })();
    match went {
        // none to follow, or it waits its turn: `settled` hears of it then
        Ok(None) | Ok(Some(runner::Launch::Later(_))) => {}
        Ok(Some(went)) => settled(app, run, target_id, Ok(went)),
        Err(e) => settled(app, run, target_id, Err(e)),
    }
}
/// How a follow-up went, for the history of the run before it.
fn entry(target_id: u64, went: Result<runner::Launch, String>) -> Value {
    let error = match went {
        Ok(runner::Launch::Started(child)) => {
            return json!({"kind":"chain","status":"ok","runId":child,"jobId":target_id})
        }
        Ok(runner::Launch::Skipped(_, why) | runner::Launch::Later(why)) => format!("The follow-up did not run: {why}"),
        Err(e) => e,
    };
    json!({"kind":"chain","status":"failed","error":error})
}
pub(super) fn settled(app: &AppHandle, run: u64, target_id: u64, went: Result<runner::Launch, String>) {
    let entry = entry(target_id, went);
    if let Ok(mut c) = connection(&app.state::<SettingsStore>()) {
        let _ = record(&mut c, run, entry.clone());
    }
    if entry["status"] == "failed" {
        crate::alerts::fire(
            app,
            "automation",
            "Automation follow-up stopped",
            entry["error"].as_str().unwrap_or("Follow-up failed."),
        );
    }
    let _ = app.emit("castle://automations", json!({"chain":true}));
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_follow_up_that_did_not_run_is_never_called_done() {
        assert_eq!(entry(4, Ok(runner::Launch::Started(9))), json!({"kind":"chain","status":"ok","runId":9,"jobId":4}));
        let e = entry(4, Ok(runner::Launch::Skipped(9, runner::HOURLY)));
        assert!(e["status"] == "failed" && e["error"].as_str().unwrap().contains(runner::HOURLY));
        assert_eq!(entry(4, Err("x".into()))["error"], "x");
    }
    #[test]
    fn depth_cycles_and_untrusted_origin() {
        let j = json!({"triggerKind":"message"});
        let p = payload(json!({"text":";calc"}), 1, "message", &j);
        let target = json!({"action":{"kind":"castle","action":"save_diary_prompt"}});
        assert!(guard(&p, 2, &target).is_err());
        assert!(guard(&p, 1, &json!({})).is_err());
        assert!(guard(&json!({"_chain":[1,2,3,4]}), 5, &json!({})).is_err());
        assert!(guard(&json!({"_chain":[1,2,3],"_untrusted":false}), 4, &target).is_ok());
        assert!(validate_policy(&json!({"name":"A","policy":{"on_success_run":"A"}})).is_err());
    }
}
