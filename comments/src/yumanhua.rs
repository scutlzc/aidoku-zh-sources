// The detail page has an empty placeholder even when the work has comments.
fn fetch(q: Query) -> Result<CommentPage> {
	let key = &q.manga_key;
	if !key.bytes().all(|b| b.is_ascii_alphanumeric()) {
		bail!("Invalid work id");
	}
	#[cfg(feature = "comments_rumanhua")]
	let (base, site) = ("http://m.rumanhua2.com", 6);
	#[cfg(feature = "comments_yumanhua")]
	let (base, site) = (crate::helper::BASE_URL, 7);
	let website = format!("{base}/{key}/");
	let doc = Request::get(&website)?.html()?;
	let form = doc
		.select_first("input.signkey")
		.ok_or_else(|| error!("Missing comment form"))?;
	let time = numeric(&form.attr("value").unwrap_or_default())?;
	let sign = form
		.attr("data-sign")
		.filter(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric()))
		.ok_or_else(|| error!("Invalid form"))?;
	let body = format!(
		"id={key}&vid=nullvid&signkey={sign}&time={time}&pl_page={}&iua=2&ref={site}",
		q.page
	);
	let raw = Request::post(format!("{base}/getpl"))?
		.header("Referer", &website)
		.header("X-Requested-With", "XMLHttpRequest")
		.header(
			"Content-Type",
			"application/x-www-form-urlencoded; charset=UTF-8",
		)
		.body(body)
		.string()?;
	let data: Value = serde_json::from_str(&raw).map_err(|_| error!("Invalid comment response"))?;
	match count(&data["code"]) {
		201 => return Ok(CommentPage::default()),
		200 => (),
		_ => bail!("Comments unavailable"),
	}
	let list = data["data"]
		.as_array()
		.ok_or_else(|| error!("Missing comments"))?;
	let mut comments = Vec::new();
	for row in list {
		let text = value(&row["cont"]);
		if text.is_empty() {
			continue;
		}
		comments.push(Item {
			id: value(&row["id"]),
			author: value(&row["nick"]),
			text,
			..Default::default()
		});
	}
	Ok(CommentPage {
		comments,
		website: None,
		has_more: list.len() >= 30,
	})
}
