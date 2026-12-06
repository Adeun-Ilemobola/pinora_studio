use crate::error::{StudioError, StudioResult};

// Each worker blocks on stdin until assigned to a Job Object. It cannot spawn the
// CLI before assignment. Descendants inherit membership and kill-on-close.
#[cfg(windows)]
pub struct ProcessTree(windows_sys::Win32::Foundation::HANDLE);

#[cfg(windows)]
unsafe impl Send for ProcessTree {}

#[cfg(windows)]
unsafe impl Sync for ProcessTree {}

#[cfg(windows)]
impl ProcessTree {
    pub fn attach(child: &std::process::Child) -> StudioResult<Self> {
        use std::{
            mem::{size_of, zeroed},
            os::windows::io::AsRawHandle,
        };
        use windows_sys::Win32::{Foundation::CloseHandle, System::JobObjects::*};
        unsafe {
            let handle = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if handle.is_null() {
                let err = std::io::Error::last_os_error();
                return Err(StudioError::process(format!(
                    "Cannot create Windows Job Object: {err}"
                ))
                .with_detail(err));
            }
            let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = zeroed();
            limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            if SetInformationJobObject(
                handle,
                JobObjectExtendedLimitInformation,
                &limits as *const _ as _,
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            ) == 0
                || AssignProcessToJobObject(handle, child.as_raw_handle()) == 0
            {
                let err = std::io::Error::last_os_error();
                CloseHandle(handle);
                return Err(StudioError::process(format!(
                    "Cannot attach worker to Job Object: {err}"
                ))
                .with_detail(err));
            }
            Ok(Self(handle))
        }
    }

    pub fn terminate(&self) -> StudioResult<()> {
        unsafe {
            if windows_sys::Win32::System::JobObjects::TerminateJobObject(self.0, 130) == 0 {
                let err = std::io::Error::last_os_error();
                return Err(
                    StudioError::process(format!("Cannot terminate process tree: {err}"))
                        .with_detail(err),
                );
            }
        }
        Ok(())
    }

    pub fn active(&self) -> StudioResult<u32> {
        use windows_sys::Win32::System::JobObjects::*;
        unsafe {
            let mut info: JOBOBJECT_BASIC_ACCOUNTING_INFORMATION = std::mem::zeroed();
            if QueryInformationJobObject(
                self.0,
                JobObjectBasicAccountingInformation,
                &mut info as *mut _ as _,
                std::mem::size_of_val(&info) as u32,
                std::ptr::null_mut(),
            ) == 0
            {
                let err = std::io::Error::last_os_error();
                return Err(StudioError::process(format!(
                    "Cannot query process tree status: {err}"
                ))
                .with_detail(err));
            }
            Ok(info.ActiveProcesses)
        }
    }
}

#[cfg(windows)]
impl Drop for ProcessTree {
    fn drop(&mut self) {
        unsafe {
            windows_sys::Win32::Foundation::CloseHandle(self.0);
        }
    }
}

#[cfg(not(windows))]
pub struct ProcessTree;

#[cfg(not(windows))]
impl ProcessTree {
    pub fn attach(_: &std::process::Child) -> StudioResult<Self> {
        Ok(Self)
    }

    pub fn terminate(&self) -> StudioResult<()> {
        Err(StudioError::unsupported(
            "Tree cancellation is only supported on Windows",
        ))
    }

    pub fn active(&self) -> StudioResult<u32> {
        Ok(0)
    }
}
