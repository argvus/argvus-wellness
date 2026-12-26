//! What every interface of ARGVUS Wellness shares: the connection to the
//! service, the requests off the interface thread, the state they show, the
//! editable settings and the texts built from them.

mod autostart;
mod connection;
pub mod format;
mod page;
mod session;
pub mod settings;
mod worker;

pub use autostart::{Autostart, AutostartError};
pub use connection::{ClientError, ServiceClient};
pub use page::Page;
pub use session::{Notice, Session};
pub use worker::{AutostartState, ClientEvent, ClientRequest, ClientWorker};
