//! The factory IBus asks for engines (contracts/ibus-dbus.md "Factory").
//!
//! When the user picks MinuxKey for a text field, IBus calls `CreateEngine("minuxkey")`; the
//! factory puts a new [`Engine`] on the bus at `/org/freedesktop/IBus/Engine/<n>` and returns that
//! path. IBus then sends that field's keys there.

use std::sync::Arc;

use zbus::fdo;
use zbus::interface;
use zbus::object_server::ObjectServer;
use zbus::zvariant::{ObjectPath, OwnedObjectPath};

use super::engine::{Engine, Service, Shared};

/// The engine name in the IBus component file.
pub const ENGINE_NAME: &str = "minuxkey";

/// Creates engines that all share one [`Shared`].
pub struct Factory {
    shared: Arc<Shared>,
    /// The number of the last engine created.
    last_id: u32,
}

impl Factory {
    /// A factory whose engines share `shared`.
    pub fn new(shared: Arc<Shared>) -> Self {
        Factory { shared, last_id: 0 }
    }
}

#[interface(name = "org.freedesktop.IBus.Factory")]
impl Factory {
    /// Puts a new engine on the bus and returns its object path.
    async fn create_engine(
        &mut self,
        name: &str,
        #[zbus(object_server)] server: &ObjectServer,
    ) -> fdo::Result<OwnedObjectPath> {
        if name != ENGINE_NAME {
            return Err(fdo::Error::Failed(format!("Cannot find engine {name}")));
        }
        self.last_id += 1;
        let path = ObjectPath::try_from(format!("/org/freedesktop/IBus/Engine/{}", self.last_id))
            .map_err(zbus::Error::from)?;
        let path = OwnedObjectPath::from(path);
        server
            .at(&path, Engine::new(Arc::clone(&self.shared), self.last_id))
            .await?;
        let service = Service {
            path: path.clone(),
            trace: self.shared.trace(),
        };
        server.at(&path, service).await?;
        Ok(path)
    }
}
