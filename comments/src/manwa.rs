fn fetch(q: Query) -> Result<CommentPage> {
	let key = numeric(&q.manga_key)?;
	let page = parent_page(&q)?;
	let base = crate::helper::base_url();
	let website = crate::helper::manga_url(&q.manga_key);
	let url = format!("{base}/api/comments?comic_id={key}&page={page}&page_size=20&sort=time");
	let response = json(url, &website)?;
	let data = &response["data"];
	if count(&response["code"]) != 200 || count(&data["page"]) != page {
		bail!("Invalid comment page");
	}
	let mut list = data["list"]
		.as_array()
		.ok_or_else(|| error!("Comments unavailable"))?;
	if let Some(id) = &q.parent_id {
		list = list
			.iter()
			.find(|r| format!("{page}:{}", value(&r["id"])) == *id)
			.and_then(|r| r["replies"].as_array())
			.ok_or_else(|| error!("Reload comments"))?;
	}
	let mut comments = Vec::new();
	for row in list {
		let text = value(&row["content"]);
		if text.is_empty() {
			continue;
		}
		let mut author = value(&row["user"]["nickname"]);
		if author.is_empty() {
			author = value(&row["user"]["username"]);
		}
		comments.push(Item {
			id: format!("{page}:{}", value(&row["id"])),
			author,
			text,
			date: Some(value(&row["created_at"])),
			reply_count: if q.parent_id.is_none() {
				row["replies"].as_array().map_or(0, |r| r.len() as u32)
			} else {
				0
			},
			..Default::default()
		});
	}
	Ok(CommentPage {
		comments,
		website: Some(website),
		has_more: q.parent_id.is_none() && page.saturating_mul(20) < count(&data["total"]),
	})
}
