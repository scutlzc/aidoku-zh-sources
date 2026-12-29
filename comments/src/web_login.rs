// Scope login to the current website. Never reuse the legacy reader session.
fn discussion_request(request: Request) -> Result<Request> {
	use aidoku::imports::defaults::defaults_get;
	let keys = defaults_get::<Vec<String>>("discussionLogin.keys").unwrap_or_default();
	let values = defaults_get::<Vec<String>>("discussionLogin.values").unwrap_or_default();
	let parts = keys
		.into_iter()
		.zip(values)
		.filter(|(k, v)| {
			!k.is_empty() && !k.contains(['=', ';', '\r', '\n']) && !v.contains([';', '\r', '\n'])
		})
		.map(|(k, v)| format!("{k}={v}"))
		.collect::<Vec<_>>();
	if parts.is_empty() {
		bail!("请先在图源设置中登录评论区");
	}
	Ok(request.header("Cookie", &parts.join("; ")))
}
