use super::{Args, Result, session};

pub(super) fn resolve_resume_arg(args: &mut Args) -> Result<()> {
    if let Some(id) = &args.resume {
        args.resume = Some(resolve_resume_id(id)?);
    }
    Ok(())
}

pub(super) fn resolve_resume_id(resume_id: &str) -> Result<String> {
    match session::find_session_by_name_or_id(resume_id) {
        Ok(full_id) => Ok(full_id),
        Err(native_err) => match crate::import::import_external_resume_id(resume_id)? {
            Some(imported_id) => Ok(imported_id),
            None => Err(native_err),
        },
    }
}
