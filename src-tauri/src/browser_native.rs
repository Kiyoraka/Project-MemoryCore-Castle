//! The few things the BROWSER window asks of the pages' own engine, per platform: WebView2 on
//! Windows, WKWebView on macOS. Kept here so browser.rs stays the same on both.

/// The address bar follows a page that moves without loading again: Facebook, YouTube and most apps move by
/// pushState, with no page load and often no new title. WebView2 says every move, a same-page one included.
/// (WebKit's own title and load events are all there is on macOS.)
pub fn follow_address(view: &tauri::Webview, app: &tauri::AppHandle, id: u32) {
    #[cfg(windows)]
    {
        let app = app.clone();
        let _ = view.with_webview(move |platform| {
            use webview2_com::{take_pwstr, SourceChangedEventHandler};
            // SAFETY: the controller is the live page's own, used on the window's thread inside with_webview
            let made = unsafe {
                platform.controller().CoreWebView2().and_then(|core| {
                    let handler = SourceChangedEventHandler::create(Box::new(move |page, _| {
                        let Some(page) = page else { return Ok(()) };
                        let mut uri = windows::core::PWSTR::null();
                        page.Source(&mut uri)?;
                        crate::browser::address_moved(&app, id, &take_pwstr(uri));
                        Ok(())
                    }));
                    let mut token = 0i64;
                    core.add_SourceChanged(&handler, &mut token)
                })
            };
            if let Err(e) = made {
                eprintln!("MemoryCore Castle: browser: the address bar cannot follow a page: {e}");
            }
        });
    }
    #[cfg(not(windows))]
    let _ = (view, app, id);
}

/// Switches the platform's own phishing and malware warning on for a page, explicitly, and says
/// what the engine reports back (Castle's console): SmartScreen on Windows, Safari's fraudulent website
/// warning on macOS. Both are on by default; this makes sure, and proves it.
pub fn harden(view: &tauri::Webview) {
    #[cfg(windows)]
    let _ = view.with_webview(|platform| {
        use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Settings8;
        use windows::core::Interface;
        // SAFETY: the controller is the live page's own, used on the window's thread inside with_webview
        let on = unsafe {
            platform.controller().CoreWebView2().and_then(|core| core.Settings()).and_then(|s| s.cast::<ICoreWebView2Settings8>()).and_then(|s| {
                s.SetIsReputationCheckingRequired(true)?;
                let mut on = windows::core::BOOL::default();
                s.IsReputationCheckingRequired(&mut on)?;
                Ok(on.as_bool())
            })
        };
        eprintln!("MemoryCore Castle: browser: SmartScreen on a page: {}", match on {
            Ok(true) => "on",
            Ok(false) => "OFF (WebView2 refused it)",
            Err(_) => "unknown (this WebView2 is too old to say)",
        });
    });
    #[cfg(target_os = "macos")]
    let _ = view.with_webview(|platform| {
        use objc2_web_kit::WKWebView;
        // SAFETY: inner() is the live WKWebView, used on the main thread inside with_webview
        unsafe {
            let web = &*(platform.inner() as *const WKWebView);
            let prefs = web.configuration().preferences();
            prefs.setFraudulentWebsiteWarningEnabled(true);
            let on = prefs.isFraudulentWebsiteWarningEnabled();
            eprintln!("MemoryCore Castle: browser: Safari's fraud warning on a page: {}", if on { "on" } else { "OFF" });
        }
    });
    #[cfg(not(any(windows, target_os = "macos")))]
    let _ = view;
}

/// Asks the page's engine to show Castle every request the page makes (its frames and workers
/// too), and refuses those browser_ads says no to before they leave. Windows only (WebView2); a
/// page opened while blocking was off is never watched, so it costs nothing.
pub fn block_ads(view: &tauri::Webview, label: String) {
    #[cfg(windows)]
    let _ = view.with_webview(move |platform| {
        use webview2_com::Microsoft::Web::WebView2::Win32::{
            ICoreWebView2_2, ICoreWebView2_22, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE,
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_PING, COREWEBVIEW2_WEB_RESOURCE_REQUEST_SOURCE_KINDS_ALL,
        };
        use windows::core::{Interface, HSTRING, PWSTR};
        // SAFETY: the live page's own engine, used on the window's thread inside with_webview
        unsafe {
            let Ok(core) = platform.controller().CoreWebView2() else { return };
            let Ok(env) = core.cast::<ICoreWebView2_2>().and_then(|c| c.Environment()) else { return };
            let every = HSTRING::from("*");
            // the newer call also shows what frames and workers ask for, where most ads load
            let watched = match core.cast::<ICoreWebView2_22>() {
                Ok(core22) => core22.AddWebResourceRequestedFilterWithRequestSourceKinds(&every, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL, COREWEBVIEW2_WEB_RESOURCE_REQUEST_SOURCE_KINDS_ALL),
                Err(_) => core.AddWebResourceRequestedFilter(&every, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL),
            };
            if watched.is_err() {
                eprintln!("MemoryCore Castle: browser: ad blocking could not watch a page");
                return;
            }
            let mut token = Default::default();
            let handler = webview2_com::WebResourceRequestedEventHandler::create(Box::new(move |_, args| {
                let Some(args) = args else { return Ok(()) };
                let mut raw = PWSTR::null();
                args.Request()?.Uri(&mut raw)?;
                let uri = webview2_com::take_pwstr(raw);
                // what the engine says the request is for: a beacon and a pixel are how a tracker reports
                let mut context = COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL;
                let kind = match args.ResourceContext(&mut context) {
                    Ok(()) if context == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_PING => crate::browser_ads::Kind::Ping,
                    Ok(()) if context == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE => crate::browser_ads::Kind::Image,
                    Ok(()) if context == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT => crate::browser_ads::Kind::Document,
                    _ => crate::browser_ads::Kind::Other,
                };
                if crate::browser_ads::judge(&label, &uri, kind) {
                    let refused = env.CreateWebResourceResponse(None, 403, &HSTRING::from("Blocked by Castle"), &HSTRING::new())?;
                    args.SetResponse(&refused)?;
                }
                Ok(())
            }));
            let _ = core.add_WebResourceRequested(&handler, &mut token);
        }
    });
    #[cfg(not(windows))]
    let _ = (view, label);
}

/// Gives a page a user agent, live, and reloads it so the site serves the layout for it: `Some` a
/// phone's, `None` the engine's own again. The page is not rebuilt, so its sign-ins stay.
pub fn set_user_agent(view: &tauri::Webview, label: String, ua: Option<&'static str>) {
    #[cfg(windows)]
    let _ = view.with_webview(move |platform| {
        use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Settings2;
        use windows::core::{Interface, HSTRING, PWSTR};
        // SAFETY: the live page's own settings, used on the window's thread inside with_webview
        unsafe {
            let Ok(core) = platform.controller().CoreWebView2() else { return };
            let Ok(settings) = core.Settings().and_then(|s| s.cast::<ICoreWebView2Settings2>()) else { return };
            // the engine's own agent is read once, before the first change, to come back to
            let own = {
                let mut kept = OWN_AGENTS.lock().unwrap();
                if !kept.contains_key(&label) {
                    let mut raw = PWSTR::null();
                    if settings.UserAgent(&mut raw).is_ok() && !raw.is_null() {
                        // take_pwstr frees the engine's string as it reads it
                        kept.insert(label.clone(), webview2_com::take_pwstr(raw));
                    }
                }
                kept.get(&label).cloned().unwrap_or_default()
            };
            let next = ua.map(str::to_string).unwrap_or(own);
            if settings.SetUserAgent(&HSTRING::from(next.as_str())).is_ok() {
                let _ = core.Reload();
            }
        }
    });
    #[cfg(target_os = "macos")]
    let _ = view.with_webview(move |platform| {
        use objc2_foundation::NSString;
        use objc2_web_kit::WKWebView;
        let _ = &label;
        // SAFETY: inner() is the live WKWebView, used on the main thread inside with_webview
        unsafe {
            let web = &*(platform.inner() as *const WKWebView);
            web.setCustomUserAgent(ua.map(NSString::from_str).as_deref());
            web.reload();
        }
    });
    #[cfg(not(any(windows, target_os = "macos")))]
    let _ = (view, label, ua);
}

/// What a page shows, as a picture taken through its own DevTools (`Page.captureScreenshot` with
/// these parameters): the base64 text the engine answers with, or why not. Gives up after `wait`.
/// WebView2 only: a macOS page is never pictured this way.
#[cfg(windows)] // platform: windows-only
pub async fn capture(view: &tauri::Webview, params: &'static str, wait: std::time::Duration) -> Result<String, String> {
    use windows::core::HSTRING;
    let (tx, rx) = std::sync::mpsc::channel::<Result<String, String>>();
    view.with_webview(move |platform| {
        let sent = tx.clone();
        // SAFETY: the live page's own engine, used on the window's thread inside with_webview
        let asked = unsafe {
            platform.controller().CoreWebView2().and_then(|core| {
                let handler = webview2_com::CallDevToolsProtocolMethodCompletedHandler::create(Box::new(move |result, json| {
                    let _ = sent.send(result.map(|_| json).map_err(|e| e.to_string()));
                    Ok(())
                }));
                core.CallDevToolsProtocolMethod(&HSTRING::from("Page.captureScreenshot"), &HSTRING::from(params), &handler)
            })
        };
        if let Err(e) = asked {
            let _ = tx.send(Err(e.to_string()));
        }
    })
    .map_err(|_| "The page could not be pictured.".to_string())?;
    let json = tauri::async_runtime::spawn_blocking(move || rx.recv_timeout(wait))
        .await
        .map_err(|_| "The page could not be pictured.".to_string())?
        .map_err(|_| "The picture took too long.".to_string())??;
    let v: serde_json::Value = serde_json::from_str(&json).map_err(|_| "The picture came back in a shape Castle does not know.".to_string())?;
    Ok(v["data"].as_str().unwrap_or("").to_string())
}

/// Each page's own user agent on Windows, read before the phone layout first changed it.
#[cfg(windows)]
static OWN_AGENTS: std::sync::Mutex<std::collections::BTreeMap<String, String>> = std::sync::Mutex::new(std::collections::BTreeMap::new());

/// A closed page's kept agent goes with it.
pub fn forget(label: &str) {
    crate::browser_ads::forget(label);
    #[cfg(windows)]
    OWN_AGENTS.lock().unwrap().remove(label);
    #[cfg(not(windows))]
    let _ = label;
}
