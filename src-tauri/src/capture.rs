//! Mirror other apps' notifications. Possible on Linux (D-Bus monitor);
//! Windows and macOS do not offer this to an unpackaged desktop app.

#[cfg(target_os = "linux")]
pub async fn run(on_notification: impl Fn(String, String, String)) -> Result<(), String> {
    use futures_util::StreamExt;
    use zbus::{message::Type, Connection, MessageStream};

    let conn = Connection::session().await.map_err(|e| e.to_string())?;
    conn.call_method(
        Some("org.freedesktop.DBus"),
        "/org/freedesktop/DBus",
        Some("org.freedesktop.DBus.Monitoring"),
        "BecomeMonitor",
        &(vec!["type='method_call',interface='org.freedesktop.Notifications',member='Notify'"], 0u32),
    )
    .await
    .map_err(|e| e.to_string())?;
    let mut stream = MessageStream::from(conn);
    while let Some(Ok(msg)) = stream.next().await {
        if msg.message_type() != Type::MethodCall {
            continue;
        }
        type Notify = (String, u32, String, String, String, Vec<String>, std::collections::HashMap<String, zbus::zvariant::OwnedValue>, i32);
        if let Ok((app, _, _, title, body, ..)) = msg.body().deserialize::<Notify>() {
            // Ignore our own, or they would appear twice.
            if !app.eq_ignore_ascii_case("ilands") {
                on_notification(app, title, body);
            }
        }
    }
    Ok(())
}

#[cfg(not(target_os = "linux"))]
pub async fn run(_on_notification: impl Fn(String, String, String)) -> Result<(), String> {
    Err("not supported on this operating system".into())
}
