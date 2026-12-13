#![forbid(unsafe_code)]
#![allow(clippy::result_large_err)]

pub mod common {
    pub mod v1 {
        tonic::include_proto!("roomly.common.v1");
    }
}

pub mod identity {
    pub mod v1 {
        tonic::include_proto!("roomly.identity.v1");
    }
}

pub mod room {
    pub mod v1 {
        tonic::include_proto!("roomly.room.v1");
    }
}

pub mod scheduler {
    pub mod v1 {
        tonic::include_proto!("roomly.scheduler.v1");
    }
}

pub mod media_control {
    pub mod v1 {
        tonic::include_proto!("roomly.media_control.v1");
    }
}

pub mod chat {
    pub mod v1 {
        tonic::include_proto!("roomly.chat.v1");
    }
}

pub mod storage {
    pub mod v1 {
        tonic::include_proto!("roomly.storage.v1");
    }
}
