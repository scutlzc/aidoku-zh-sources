fn fetch(q: Query) -> Result<CommentPage> {
	let key = numeric(&q.manga_key)?;
	let website = crate::helper::manga_url(&q.manga_key);
	let url = format!(
		"{}/comments?contentId={key}&page={}&size=15&sort=time&order=desc",
		crate::helper::BASE_URL,
		q.page
	);
	let data = json(url, &website)?;
	if data["success"] != true || data["commentsEnabled"] == false {
		bail!("Comments unavailable");
	}
	let list = data["items"]
		.as_array()
		.ok_or_else(|| error!("Missing comments"))?;
	let mut comments = Vec::new();
	for row in list {
		let text = value(&row["body"]);
		if text.is_empty() {
			continue;
		}
		comments.push(Item {
			id: value(&row["id"]),
			author: value(&row["nickname"]),
			text,
			date: Some(value(&row["created_at_display"])),
			..Default::default()
		});
	}
	Ok(CommentPage {
		comments,
		website: Some(website),
		has_more: q.page.saturating_mul(15) < count(&data["total"]),
	})
}
