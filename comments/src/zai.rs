// The web client returns ordered threads separately from the comment dictionary.
fn fetch(q: Query) -> Result<CommentPage> {
	let key = numeric(&q.manga_key)?;
	#[cfg(feature = "comments_zaimanhua")]
	let kind = 4;
	#[cfg(feature = "comments_zaimanhuanovel")]
	let kind = 1;
	let url = format!(
		"https://manhua.zaimanhua.com/app/v1/comment/list?objId={key}&sortBy=1&type={kind}&page={}&size=20",
		q.page
	);
	let response = json(url, "https://www.zaimanhua.com/")?;
	if count(&response["errno"]) != 0 {
		bail!("Comments unavailable");
	}
	let data = &response["data"];
	let list = data["commentIdList"]
		.as_array()
		.ok_or_else(|| error!("Missing discussion list"))?;
	let mut comments = Vec::new();
	for pair in list {
		let mut ids = pair.as_str().unwrap_or_default().split(',');
		let id = ids.next().ok_or_else(|| error!("Missing id"))?;
		let row = &data["commentList"][id];
		let mut text = value(&row["content"]);
		if text.is_empty() {
			continue;
		}
		if let Some(name) = ids
			.next()
			.and_then(|k| data["commentList"][k]["nickname"].as_str())
		{
			text = format!("@{name} {text}");
		}
		comments.push(Item {
			id: id.to_string(),
			author: value(&row["nickname"]),
			text,
			..Default::default()
		});
	}
	Ok(CommentPage {
		comments,
		website: None,
		has_more: q.page.saturating_mul(20) < count(&data["total"]),
	})
}
