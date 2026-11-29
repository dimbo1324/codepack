use crate::join::RawSocket;
use crate::model::{ProcessInfo, SystemError};

pub(crate) fn processes() -> Result<Vec<ProcessInfo>, SystemError> {
    Err(SystemError::Unsupported)
}

pub(crate) fn sockets() -> Result<Vec<RawSocket>, SystemError> {
    Err(SystemError::Unsupported)
}
