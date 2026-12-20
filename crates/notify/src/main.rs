mod state;
use state::{Item, State};
use std::{
    collections::HashMap,
    sync::{Arc, Condvar, Mutex, MutexGuard},
    time::Instant,
};
use zbus::{
    blocking::connection::Builder, fdo, interface, object_server::SignalEmitter,
    zvariant::OwnedValue, Connection,
};

const SERVICE: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";
const INBOX: &str = "org.keryxlinux.Notifications";
const INBOX_PATH: &str = "/org/keryxlinux/Notifications";

#[derive(Default)]
struct Shared {
    state: Mutex<State>,
    wake: Condvar,
}
impl Shared {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
}
struct Notifications(Arc<Shared>);
struct Inbox(Arc<Shared>);
#[interface(name = "org.freedesktop.Notifications")]
impl Notifications {
    fn get_capabilities(&self) -> Vec<String> {
        vec!["body".into()]
    }
    #[zbus(out_args("name", "vendor", "version", "spec_version"))]
    fn get_server_information(&self) -> (&str, &str, &str, &str) {
        ("Keryx Inbox", "Keryx", env!("CARGO_PKG_VERSION"), "1.2")
    }
    #[allow(clippy::too_many_arguments)]
    async fn notify(
        &self,
        app_name: &str,
        replaces_id: u32,
        app_icon: &str,
        summary: &str,
        body: &str,
        actions: Vec<String>,
        hints: HashMap<String, OwnedValue>,
        expire_timeout: i32,
        #[zbus(connection)] conn: &Connection,
    ) -> fdo::Result<u32> {
        let _ = (app_icon, actions);
        let transient = hints
            .get("transient")
            .and_then(|v| bool::try_from(v).ok())
            .unwrap_or(false);
        let (id, evicted, dnd) = {
            let mut s = self.0.state();
            let (id, evicted) = s.add(
                replaces_id,
                (app_name, summary, body),
                expire_timeout,
                transient,
                Instant::now(),
            );
            (id, evicted, s.dnd)
        };
        self.0.wake.notify_one();
        if let Some(old) = evicted {
            conn.emit_signal(
                None::<&str>,
                PATH,
                SERVICE,
                "NotificationClosed",
                &(old, 4u32),
            )
            .await?;
        }
        conn.emit_signal(None::<&str>, INBOX_PATH, INBOX, "Changed", &())
            .await?;
        if !dnd {
            conn.emit_signal(None::<&str>, INBOX_PATH, INBOX, "Alert", &(id,))
                .await?;
        }
        Ok(id)
    }
    async fn close_notification(
        &self,
        id: u32,
        #[zbus(connection)] conn: &Connection,
    ) -> fdo::Result<()> {
        if !self.0.state().close(id) {
            return Err(fdo::Error::Failed(
                "Notification is no longer active".into(),
            ));
        }
        self.0.wake.notify_one();
        conn.emit_signal(
            None::<&str>,
            PATH,
            SERVICE,
            "NotificationClosed",
            &(id, 3u32),
        )
        .await?;
        conn.emit_signal(None::<&str>, INBOX_PATH, INBOX, "Changed", &())
            .await?;
        Ok(())
    }
    #[zbus(signal)]
    async fn notification_closed(
        emitter: &SignalEmitter<'_>,
        id: u32,
        reason: u32,
    ) -> zbus::Result<()>;
    #[zbus(signal)]
    async fn action_invoked(
        emitter: &SignalEmitter<'_>,
        id: u32,
        action_key: &str,
    ) -> zbus::Result<()>;
}
#[interface(name = "org.keryxlinux.Notifications")]
impl Inbox {
    fn get_recent(&self) -> Vec<Item> {
        self.0.state().recent()
    }
    fn get_active(&self, id: u32) -> Vec<Item> {
        self.0.state().active(id)
    }
    fn get_dnd(&self) -> bool {
        self.0.state().dnd
    }
    async fn set_dnd(&self, on: bool, #[zbus(connection)] conn: &Connection) -> fdo::Result<()> {
        self.0.state().dnd = on;
        conn.emit_signal(None::<&str>, INBOX_PATH, INBOX, "Changed", &())
            .await?;
        Ok(())
    }
    async fn clear_history(&self, #[zbus(connection)] conn: &Connection) -> fdo::Result<()> {
        let ids = self.0.state().clear();
        self.0.wake.notify_one();
        for id in ids {
            conn.emit_signal(
                None::<&str>,
                PATH,
                SERVICE,
                "NotificationClosed",
                &(id, 2u32),
            )
            .await?;
        }
        conn.emit_signal(None::<&str>, INBOX_PATH, INBOX, "Changed", &())
            .await?;
        Ok(())
    }
    #[zbus(signal)]
    async fn changed(emitter: &SignalEmitter<'_>) -> zbus::Result<()>;
    #[zbus(signal)]
    async fn alert(emitter: &SignalEmitter<'_>, id: u32) -> zbus::Result<()>;
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    if let Ok(address) = std::env::var("DBUS_SESSION_BUS_ADDRESS") {
        if !address.split(';').all(|a| a.starts_with("unix:")) {
            return Err("Keryx Inbox requires a local Unix session bus".into());
        }
    }
    let state = Arc::new(Shared::default());
    let conn = Builder::session()?
        .name(SERVICE)?
        .serve_at(PATH, Notifications(state.clone()))?
        .serve_at(INBOX_PATH, Inbox(state.clone()))?
        .build()?;
    // Wait indefinitely if there are no expiring notifications. No polling while idle.
    loop {
        let mut s = state.state();
        let ids = loop {
            let now = Instant::now();
            let ids = s.expired(now);
            if !ids.is_empty() {
                break ids;
            }
            s = match s.deadline() {
                None => state.wake.wait(s).unwrap_or_else(|e| e.into_inner()),
                Some(d) => {
                    state
                        .wake
                        .wait_timeout(s, d.saturating_duration_since(now))
                        .unwrap_or_else(|e| e.into_inner())
                        .0
                }
            };
        };
        drop(s);
        for id in ids {
            conn.emit_signal(
                None::<&str>,
                PATH,
                SERVICE,
                "NotificationClosed",
                &(id, 1u32),
            )?;
        }
        conn.emit_signal(None::<&str>, INBOX_PATH, INBOX, "Changed", &())?;
    }
}

#[cfg(test)]
mod wire_tests {
    use super::*;
    use zbus::object_server::Interface;
    #[test]
    fn generated_dbus_surface_matches_panel_api() {
        let state = Arc::new(Shared::default());
        let mut standard = String::new();
        Notifications(state.clone()).introspect_to_writer(&mut standard, 0);
        for member in [
            "GetCapabilities",
            "GetServerInformation",
            "Notify",
            "CloseNotification",
            "NotificationClosed",
        ] {
            assert!(
                standard.contains(&format!("name=\"{member}\"")),
                "{standard}"
            );
        }
        assert!(standard.contains("type=\"a{sv}\""));
        let mut center = String::new();
        Inbox(state).introspect_to_writer(&mut center, 0);
        for member in [
            "GetRecent",
            "GetActive",
            "GetDnd",
            "SetDnd",
            "ClearHistory",
            "Changed",
            "Alert",
        ] {
            assert!(center.contains(&format!("name=\"{member}\"")), "{center}");
        }
        assert!(center.contains("type=\"a(usss)\""));
    }

    #[test]
    fn serialized_dbus_round_trip_in_memory() {
        // No listeners or accounts: two real D-Bus endpoints exchanging messages in RAM.
        use zbus::{connection::socket::Channel, Guid};
        let shared = Arc::new(Shared::default());
        let (a, b) = Channel::pair();
        let guid = Guid::generate();
        let _server = Builder::authenticated_socket(a, guid.clone())
            .unwrap()
            .p2p()
            .serve_at(PATH, Notifications(shared.clone()))
            .unwrap()
            .serve_at(INBOX_PATH, Inbox(shared))
            .unwrap()
            .build()
            .unwrap();
        let client = Builder::authenticated_socket(b, guid)
            .unwrap()
            .p2p()
            .build()
            .unwrap();
        let req = (
            "Clock",
            0u32,
            "",
            "Tea",
            "Ready",
            Vec::<String>::new(),
            HashMap::<String, OwnedValue>::new(),
            0i32,
        );
        let id: u32 = client
            .call_method(None::<&str>, PATH, Some(SERVICE), "Notify", &req)
            .unwrap()
            .body()
            .deserialize()
            .unwrap();
        assert_eq!(id, 1);
        let recent: Vec<Item> = client
            .call_method(None::<&str>, INBOX_PATH, Some(INBOX), "GetRecent", &())
            .unwrap()
            .body()
            .deserialize()
            .unwrap();
        assert_eq!(
            recent,
            vec![(1, "Clock".into(), "Tea".into(), "Ready".into())]
        );
        client
            .call_method(None::<&str>, INBOX_PATH, Some(INBOX), "SetDnd", &(true,))
            .unwrap();
        let dnd: bool = client
            .call_method(None::<&str>, INBOX_PATH, Some(INBOX), "GetDnd", &())
            .unwrap()
            .body()
            .deserialize()
            .unwrap();
        assert!(dnd);
        client
            .call_method(
                None::<&str>,
                PATH,
                Some(SERVICE),
                "CloseNotification",
                &(id,),
            )
            .unwrap();
        let recent: Vec<Item> = client
            .call_method(None::<&str>, INBOX_PATH, Some(INBOX), "GetRecent", &())
            .unwrap()
            .body()
            .deserialize()
            .unwrap();
        assert!(recent.is_empty());
    }
}
