//! The outreach desk's pure parts: one letter sent to a list of training-session leads, and what
//! comes back. Here are only the rules, with no network, no database and no window: the letter
//! filled for one lead, the opt-out line it must carry, who a blast sends to and why the others are
//! left out, the daily cap over a rolling 24 hours, the pause between two letters, the
//! List-Unsubscribe header, what kind of answer came back, and how an answer moves a lead's stage.
//! The rules come from the owner's own outreach tool, where they were proven on real blasts first.
//! The commands and the screen that use them come later.

use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::sync::OnceLock;

/// Letters a mailbox may send in any rolling 24 hours.
pub const CAP: u32 = 300;

/// The rolling window, in seconds.
pub const DAY: u64 = 24 * 60 * 60;

/// The shortest and the longest pause between two letters, in seconds.
pub const PAUSE_MIN: u64 = 2;
pub const PAUSE_MAX: u64 = 4;

/// The placeholders a letter may use. Nothing else is filled.
const PLACES: [&str; 3] = ["name", "company", "trainer"];

/// One person on the list.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Lead {
    pub id: String,
    pub name: String,
    pub company: String,
    pub email: String,
}

fn re(cell: &'static OnceLock<Regex>, pattern: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(pattern).expect("a fixed pattern"))
}

// ------------------------------------------------------------------ the letter

/// The letter filled for one lead: `{{name}}`, `{{company}}` and `{{trainer}}`, nothing more.
/// A placeholder the desk does not know, a `{{` left open, or a value that is empty where the
/// letter asks for it is an error sentence, so no half-filled letter ever leaves.
pub fn merge(template: &str, lead: &Lead, trainer: &str) -> Result<String, String> {
    let mut out = String::with_capacity(template.len() + 64);
    let mut rest = template;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find("}}") else {
            return Err("The letter has a {{ that is never closed with }}.".to_string());
        };
        let key = after[..end].trim();
        let value = match key {
            "name" => lead.name.trim(),
            "company" => lead.company.trim(),
            "trainer" => trainer.trim(),
            _ => {
                return Err(format!(
                    "The letter asks for {{{{{key}}}}}, and only {} can be filled.",
                    PLACES.map(|p| format!("{{{{{p}}}}}")).join(", ")
                ))
            }
        };
        if value.is_empty() {
            let who = if key == "trainer" { "This blast".to_string() } else { format!("Lead {}", lead.id) };
            return Err(format!("{who} has no {key} for {{{{{key}}}}}."));
        }
        out.push_str(value);
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    Ok(out)
}

/// Whether the letter tells the reader how to stop the letters: `reply STOP` or the Malay
/// `balas STOP`, with or without quotes, in any case.
pub fn has_stop_line(body: &str) -> bool {
    static CELL: OnceLock<Regex> = OnceLock::new();
    re(&CELL, r#"(?i)(reply|balas)\s+["“”']?stop["“”']?"#).is_match(body)
}

/// The check a letter passes before any blast: a subject, a body, the opt-out line, and only
/// placeholders the desk can fill. The answer is the first thing wrong, in one sentence.
pub fn check_template(subject: &str, body: &str) -> Result<(), String> {
    if subject.trim().is_empty() {
        return Err("The letter has no subject.".to_string());
    }
    if body.trim().is_empty() {
        return Err("The letter has no body.".to_string());
    }
    if !has_stop_line(body) {
        return Err("The letter has no opt-out line. Add one such as: Reply STOP and we will not write again."
            .to_string());
    }
    let sample = Lead { id: "sample".into(), name: "x".into(), company: "x".into(), email: String::new() };
    merge(subject, &sample, "x")?;
    merge(body, &sample, "x")?;
    Ok(())
}

// ------------------------------------------------------------------ who it goes to

/// Whether a text looks like one email address: one `@`, something before it, a dot in the part
/// after it, no spaces. A simple check, not the whole mail standard.
pub fn valid_email(address: &str) -> bool {
    let a = address.trim();
    if a.is_empty() || a.chars().any(|c| c.is_whitespace() || c.is_control() || "<>,;\"".contains(c)) {
        return false;
    }
    let mut parts = a.split('@');
    let (Some(local), Some(domain), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    !local.is_empty()
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !domain.contains("..")
}

/// Why a lead is left out of a blast.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Skip {
    /// They asked for no more letters.
    OptedOut,
    /// A letter to them came back undelivered.
    Bounced,
    /// This letter already went to them.
    AlreadySent,
    /// The lead has no address.
    NoEmail,
    /// The address is not one address.
    InvalidEmail,
    /// Another lead earlier in the list has the same address.
    Duplicate,
}

impl Skip {
    /// The reason in plain words, for the screen.
    pub fn words(self) -> &'static str {
        match self {
            Skip::OptedOut => "opted out",
            Skip::Bounced => "bounced",
            Skip::AlreadySent => "already sent",
            Skip::NoEmail => "no email",
            Skip::InvalidEmail => "invalid email",
            Skip::Duplicate => "a duplicate address",
        }
    }
}

/// One lead and whether the blast sends to them: `skip` is empty when it does.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Verdict {
    pub lead: Lead,
    pub skip: Option<Skip>,
}

fn key(address: &str) -> String {
    address.trim().to_lowercase()
}

/// Every lead in list order, each with the reason it is left out or none when the letter goes.
/// `already_sent`, `opted_out` and `bounced` are email addresses; case and spaces do not matter.
/// The checks run in this order: no email, invalid email, opted out, bounced, already sent, and
/// a second lead with an address already picked.
pub fn pick(leads: &[Lead], already_sent: &[String], opted_out: &[String], bounced: &[String]) -> Vec<Verdict> {
    let set = |list: &[String]| list.iter().map(|a| key(a)).collect::<HashSet<String>>();
    let (sent, stop, bounce) = (set(already_sent), set(opted_out), set(bounced));
    let mut picked: HashSet<String> = HashSet::new();
    leads
        .iter()
        .map(|lead| {
            let address = key(&lead.email);
            let skip = if address.is_empty() {
                Some(Skip::NoEmail)
            } else if !valid_email(&address) {
                Some(Skip::InvalidEmail)
            } else if stop.contains(&address) {
                Some(Skip::OptedOut)
            } else if bounce.contains(&address) {
                Some(Skip::Bounced)
            } else if sent.contains(&address) {
                Some(Skip::AlreadySent)
            } else if !picked.insert(address) {
                Some(Skip::Duplicate)
            } else {
                None
            };
            Verdict { lead: lead.clone(), skip }
        })
        .collect()
}

// ------------------------------------------------------------------ the cap

fn in_window(sent_times: &[u64], now: u64) -> impl Iterator<Item = u64> + '_ {
    sent_times.iter().copied().filter(move |&t| t <= now && now - t < DAY)
}

/// Letters still allowed now: the cap less the letters sent in the 24 hours up to `now`.
/// Times are seconds; a letter exactly 24 hours old no longer counts. Never below zero.
pub fn left_today(sent_times: &[u64], now: u64, cap: u32) -> u32 {
    let inside = in_window(sent_times, now).count();
    cap.saturating_sub(u32::try_from(inside).unwrap_or(u32::MAX))
}

/// How many letters of a batch go now: the whole batch, or as many as are left.
pub fn fit(batch_len: usize, left: u32) -> usize {
    batch_len.min(left as usize)
}

/// When the oldest letter in the window ages out and frees one more place, in seconds; none when
/// the window is empty.
pub fn next_free(sent_times: &[u64], now: u64) -> Option<u64> {
    in_window(sent_times, now).min().map(|t| t + DAY)
}

/// Whether the mail server's refusal says the mailbox reached its sending limit, so the blast
/// stops for today rather than trying the next letter.
pub fn is_limit_refusal(text: &str) -> bool {
    static CELL: OnceLock<Regex> = OnceLock::new();
    re(&CELL, r"(?i)5\.4\.5|sending limit|limit exceeded|quota|4\.7\.0|try again later").is_match(text)
}

// ------------------------------------------------------------------ between two letters

/// The pause before the next letter, 2 to 4 whole seconds, from one random byte the caller draws.
pub fn pause_secs(random: u8) -> u64 {
    PAUSE_MIN + u64::from(random) % (PAUSE_MAX - PAUSE_MIN + 1)
}

/// The List-Unsubscribe header's value for the sending mailbox:
/// `<mailto:{mailbox}?subject=unsubscribe>`. A mailbox that is not one address is refused.
pub fn list_unsubscribe(mailbox: &str) -> Result<String, String> {
    let m = mailbox.trim();
    if !valid_email(m) {
        return Err(format!("{m:?} is not an email address the unsubscribe line can point to."));
    }
    Ok(format!("<mailto:{m}?subject=unsubscribe>"))
}

// ------------------------------------------------------------------ what came back

/// The kind of message that came back on a blast's thread.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ReplyKind {
    /// A person wrote back.
    Reply,
    /// A person asked for no more letters.
    Stop,
    /// The letter could not be delivered, for good.
    Bounce,
    /// The mail server is still trying; not a bounce yet.
    Delay,
    /// An out-of-office or other automatic answer; nobody read the letter yet.
    Auto,
}

/// The words of a person's own answer: the text before the quoted letter, its first 200
/// characters. A reply that quotes our opt-out line is still a reply.
fn own_words(body: &str) -> String {
    static WROTE: OnceLock<Regex> = OnceLock::new();
    let wrote = re(&WROTE, r"(?i)^\s*(on .+ wrote:|pada .+ menulis:|-+\s*original message\s*-+|from:\s)");
    let mut kept = String::new();
    for line in body.lines() {
        if line.trim_start().starts_with('>') || wrote.is_match(line) {
            break;
        }
        kept.push_str(line);
        kept.push(' ');
    }
    kept.chars().take(200).collect()
}

/// What came back: a delivery notice (a delay or a bounce), a stop, an automatic answer, or a
/// reply. A stop wins over a reply. The words are English and Malay, like the owner's tool.
pub fn classify(subject: &str, body: &str, from: &str) -> ReplyKind {
    static NOTICE_FROM: OnceLock<Regex> = OnceLock::new();
    static NOTICE_SUBJECT: OnceLock<Regex> = OnceLock::new();
    static DELAY_SUBJECT: OnceLock<Regex> = OnceLock::new();
    static FINAL_SUBJECT: OnceLock<Regex> = OnceLock::new();
    static DELAY_BODY: OnceLock<Regex> = OnceLock::new();
    static STOP_WORDS: OnceLock<Regex> = OnceLock::new();
    static AUTO_REPLY: OnceLock<Regex> = OnceLock::new();

    let notice = re(&NOTICE_FROM, r"(?i)mailer-daemon|postmaster|mail delivery subsystem").is_match(from)
        || re(&NOTICE_SUBJECT, r"(?i)delivery status notification|undeliverable").is_match(subject);
    if notice {
        // The subject decides a final failure over a delay: the first notices of a retry say
        // "Delivery incomplete", the last one says "(Failure)" for the same address.
        if re(&DELAY_SUBJECT, r"(?i)\(delay\)|delayed").is_match(subject) {
            return ReplyKind::Delay;
        }
        let final_word = re(&FINAL_SUBJECT, r"(?i)failure|undeliver|returned").is_match(subject);
        if !final_word && re(&DELAY_BODY, r"(?i)delivery incomplete|temporary problem").is_match(body) {
            return ReplyKind::Delay;
        }
        return ReplyKind::Bounce;
    }
    let text = format!("{subject} {}", own_words(body));
    let stop = re(
        &STOP_WORDS,
        r"(?i)\bstop\b|unsubscribe|remove me|jangan email|jangan hubungi|tak berminat, jangan|please don.?t contact",
    );
    if stop.is_match(&text) {
        return ReplyKind::Stop;
    }
    if re(&AUTO_REPLY, r"(?i)automatic reply|out of office|auto.?reply|balasan automatik").is_match(&text) {
        return ReplyKind::Auto;
    }
    ReplyKind::Reply
}

// ------------------------------------------------------------------ a lead's stage

/// Where a lead stands.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Stage {
    New,
    Contacted,
    Replied,
    Meeting,
    Won,
    Lost,
}

impl Stage {
    /// How far along the stage is. Won and Lost are both an end.
    pub fn rank(self) -> u8 {
        match self {
            Stage::New => 0,
            Stage::Contacted => 1,
            Stage::Replied => 2,
            Stage::Meeting => 3,
            Stage::Won | Stage::Lost => 4,
        }
    }
}

/// A lead after one message came back.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AfterReply {
    pub stage: Stage,
    /// They asked for no more letters.
    pub opted_out: bool,
    /// The address does not take mail.
    pub bounced: bool,
}

/// How one message moves a lead. A reply moves New or Contacted to Replied. A stop marks them
/// opted out and keeps the stage. A bounce marks the address and keeps the stage. A delay and an
/// automatic answer change nothing. A stage never moves backwards.
pub fn after_reply(stage: Stage, kind: ReplyKind) -> AfterReply {
    let mut out = AfterReply { stage, opted_out: false, bounced: false };
    match kind {
        ReplyKind::Reply if stage.rank() < Stage::Replied.rank() => out.stage = Stage::Replied,
        ReplyKind::Stop => out.opted_out = true,
        ReplyKind::Bounce => out.bounced = true,
        _ => {}
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lead(id: &str, name: &str, company: &str, email: &str) -> Lead {
        Lead { id: id.into(), name: name.into(), company: company.into(), email: email.into() }
    }

    fn s(list: &[&str]) -> Vec<String> {
        list.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn merge_fills_the_three_places() {
        let l = lead("7", "Aminah", "Kedai Buku Sdn Bhd", "a@b.my");
        let out = merge("Hi {{name}} of {{ company }}, {{trainer}} here.", &l, "Farid").unwrap();
        assert_eq!(out, "Hi Aminah of Kedai Buku Sdn Bhd, Farid here.");
        assert_eq!(merge("No places at all.", &l, "").unwrap(), "No places at all.");
    }

    #[test]
    fn merge_refuses_an_unknown_place() {
        let l = lead("7", "Aminah", "Co", "a@b.my");
        let err = merge("Hi {{first_name}}", &l, "Farid").unwrap_err();
        assert!(err.contains("{{first_name}}"), "{err}");
        assert!(err.contains("{{name}}, {{company}}, {{trainer}}"), "{err}");
    }

    #[test]
    fn merge_refuses_an_empty_value_and_an_open_brace() {
        let l = lead("7", "Aminah", "  ", "a@b.my");
        assert_eq!(merge("At {{company}}", &l, "F").unwrap_err(), "Lead 7 has no company for {{company}}.");
        assert_eq!(merge("{{trainer}}", &l, " ").unwrap_err(), "This blast has no trainer for {{trainer}}.");
        assert!(merge("Hi {{name", &l, "F").is_err());
        // an empty value the letter never asks for is fine
        assert_eq!(merge("Hi {{name}}", &l, "").unwrap(), "Hi Aminah");
    }

    #[test]
    fn merge_does_not_fill_twice() {
        let l = lead("7", "{{company}}", "Co", "a@b.my");
        assert_eq!(merge("{{name}}", &l, "F").unwrap(), "{{company}}");
    }

    #[test]
    fn stop_line_in_english_and_malay() {
        assert!(has_stop_line("Not for you? Reply STOP and we will not write again."));
        assert!(has_stop_line("Tidak berminat? Balas \"STOP\" sahaja."));
        assert!(has_stop_line("reply   stop"));
        assert!(!has_stop_line("Just ignore this letter."));
        assert!(!has_stop_line("Reply to book a seat. Stop by anytime."));
    }

    #[test]
    fn check_template_refuses_a_letter_without_the_opt_out_line() {
        let err = check_template("Training", "Hi {{name}}, join us.").unwrap_err();
        assert!(err.contains("opt-out"), "{err}");
        assert!(check_template("Training for {{company}}", "Hi {{name}}. Reply STOP to stop.").is_ok());
        assert!(check_template(" ", "Reply STOP").is_err());
        assert!(check_template("Hi", "").is_err());
        assert!(check_template("Hi {{nama}}", "Reply STOP").is_err());
    }

    #[test]
    fn valid_email_is_simple() {
        assert!(valid_email("hr@company.com.my"));
        assert!(!valid_email("hr@company"));
        assert!(!valid_email("hr@@company.com"));
        assert!(!valid_email("@company.com"));
        assert!(!valid_email("h r@company.com"));
        assert!(!valid_email("hr@company..com"));
    }

    #[test]
    fn pick_gives_a_reason_for_each_left_out() {
        let leads = vec![
            lead("1", "A", "Co", "go@one.com"),
            lead("2", "B", "Co", "STOP@two.com"),
            lead("3", "C", "Co", "gone@three.com"),
            lead("4", "D", "Co", "done@four.com"),
            lead("5", "E", "Co", ""),
            lead("6", "F", "Co", "not-an-address"),
            lead("7", "G", "Co", " Go@One.com "),
            lead("8", "H", "Co", "fresh@eight.com"),
        ];
        let out = pick(&leads, &s(&["done@four.com"]), &s(&["stop@two.com"]), &s(&["GONE@three.com"]));
        let skips: Vec<Option<Skip>> = out.iter().map(|v| v.skip).collect();
        assert_eq!(
            skips,
            vec![
                None,
                Some(Skip::OptedOut),
                Some(Skip::Bounced),
                Some(Skip::AlreadySent),
                Some(Skip::NoEmail),
                Some(Skip::InvalidEmail),
                Some(Skip::Duplicate),
                None,
            ]
        );
        assert_eq!(out[0].lead.id, "1");
        assert_eq!(Skip::OptedOut.words(), "opted out");
    }

    #[test]
    fn the_cap_at_299_300_and_301() {
        let now = 10 * DAY;
        let times = |n: u64| (0..n).map(|i| now - i * 60).collect::<Vec<u64>>();
        assert_eq!(left_today(&times(299), now, CAP), 1);
        assert_eq!(left_today(&times(300), now, CAP), 0);
        assert_eq!(left_today(&times(301), now, CAP), 0);
        assert_eq!(left_today(&[], now, CAP), 300);
    }

    #[test]
    fn the_window_rolls() {
        let now = 10 * DAY;
        // exactly 24 hours old is out; one second younger is in; the future does not count
        let times = [now - DAY, now - DAY + 1, now + 5];
        assert_eq!(left_today(&times, now, 3), 2);
        assert_eq!(left_today(&[5], 10, 1), 0);
        assert_eq!(next_free(&times, now), Some(now + 1));
        assert_eq!(next_free(&[], now), None);
    }

    #[test]
    fn fit_takes_what_is_left() {
        assert_eq!(fit(50, 300), 50);
        assert_eq!(fit(301, 300), 300);
        assert_eq!(fit(10, 0), 0);
    }

    #[test]
    fn a_limit_refusal_is_known() {
        assert!(is_limit_refusal("550 5.4.5 Daily user sending limit exceeded."));
        assert!(is_limit_refusal("421 4.7.0 Try again later"));
        assert!(!is_limit_refusal("550 5.1.1 The email account does not exist."));
    }

    #[test]
    fn the_pause_is_two_to_four_seconds() {
        assert_eq!(pause_secs(0), 2);
        assert_eq!(pause_secs(1), 3);
        assert_eq!(pause_secs(2), 4);
        assert!((0..=255u8).all(|b| (2..=4).contains(&pause_secs(b))));
    }

    #[test]
    fn list_unsubscribe_points_to_the_mailbox() {
        assert_eq!(
            list_unsubscribe(" desk@training.my ").unwrap(),
            "<mailto:desk@training.my?subject=unsubscribe>"
        );
        assert!(list_unsubscribe("desk").is_err());
        assert!(list_unsubscribe("desk@training.my\r\nBcc: x@y.z").is_err());
    }

    #[test]
    fn classify_a_plain_reply() {
        assert_eq!(classify("Re: Training", "Yes, please send the dates.", "hr@co.my"), ReplyKind::Reply);
    }

    #[test]
    fn classify_stop_in_english_and_malay() {
        assert_eq!(classify("Re: Training", "STOP", "a@co.my"), ReplyKind::Stop);
        assert_eq!(classify("Unsubscribe", "", "a@co.my"), ReplyKind::Stop);
        assert_eq!(classify("Re: Latihan", "Tolong jangan email saya lagi.", "a@co.my"), ReplyKind::Stop);
        assert_eq!(classify("Re: Latihan", "Jangan hubungi kami.", "a@co.my"), ReplyKind::Stop);
        assert_eq!(classify("Re: Latihan", "Tak berminat, jangan hantar lagi.", "a@co.my"), ReplyKind::Stop);
        assert_eq!(classify("Re: x", "Please don't contact us again", "a@co.my"), ReplyKind::Stop);
    }

    #[test]
    fn stop_wins_over_a_reply_but_a_quoted_letter_is_not_a_stop() {
        assert_eq!(classify("Re: Training", "Thanks, but please remove me.", "a@co.my"), ReplyKind::Stop);
        let quoted = "Sounds good, what are the dates?\n\nOn Mon, 7 Dec 2026, Desk wrote:\n> Reply STOP and we will not write again.";
        assert_eq!(classify("Re: Training", quoted, "a@co.my"), ReplyKind::Reply);
        let marked = "Interested.\n> Balas STOP sahaja.";
        assert_eq!(classify("Re: Latihan", marked, "a@co.my"), ReplyKind::Reply);
    }

    #[test]
    fn classify_a_bounce_and_a_delay() {
        let from = "Mail Delivery Subsystem <mailer-daemon@googlemail.com>";
        assert_eq!(
            classify("Delivery Status Notification (Failure)", "Address not found. Reply STOP", from),
            ReplyKind::Bounce
        );
        assert_eq!(classify("Undeliverable: Training", "", "postmaster@co.my"), ReplyKind::Bounce);
        assert_eq!(classify("Delivery Status Notification (Delay)", "", from), ReplyKind::Delay);
        assert_eq!(
            classify("Delivery Status Notification", "Delivery incomplete. There was a temporary problem.", from),
            ReplyKind::Delay
        );
        // the final notice for the same address is a bounce even if it repeats the retry words
        assert_eq!(
            classify("Delivery Status Notification (Failure)", "Delivery incomplete earlier.", from),
            ReplyKind::Bounce
        );
    }

    #[test]
    fn classify_an_automatic_answer() {
        assert_eq!(classify("Automatic reply: Training", "I am away.", "a@co.my"), ReplyKind::Auto);
        assert_eq!(classify("Balasan automatik", "Saya bercuti.", "a@co.my"), ReplyKind::Auto);
    }

    #[test]
    fn a_reply_moves_new_and_contacted_forward_only() {
        assert_eq!(after_reply(Stage::New, ReplyKind::Reply).stage, Stage::Replied);
        assert_eq!(after_reply(Stage::Contacted, ReplyKind::Reply).stage, Stage::Replied);
        for later in [Stage::Replied, Stage::Meeting, Stage::Won, Stage::Lost] {
            assert_eq!(after_reply(later, ReplyKind::Reply).stage, later);
        }
    }

    #[test]
    fn a_stop_marks_opted_out_and_keeps_the_stage() {
        let out = after_reply(Stage::Meeting, ReplyKind::Stop);
        assert_eq!(out, AfterReply { stage: Stage::Meeting, opted_out: true, bounced: false });
        let out = after_reply(Stage::Contacted, ReplyKind::Bounce);
        assert_eq!(out, AfterReply { stage: Stage::Contacted, opted_out: false, bounced: true });
        for kind in [ReplyKind::Delay, ReplyKind::Auto] {
            assert_eq!(after_reply(Stage::Contacted, kind), AfterReply { stage: Stage::Contacted, opted_out: false, bounced: false });
        }
    }

    #[test]
    fn kinds_travel_in_camel_case() {
        assert_eq!(serde_json::to_string(&ReplyKind::Stop).unwrap(), "\"stop\"");
        assert_eq!(serde_json::to_string(&Skip::AlreadySent).unwrap(), "\"alreadySent\"");
        let v = serde_json::to_value(after_reply(Stage::New, ReplyKind::Stop)).unwrap();
        assert_eq!(v["optedOut"], true);
    }
}
