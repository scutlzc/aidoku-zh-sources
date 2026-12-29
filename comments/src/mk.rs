fn fetch(q: Query) -> Result<CommentPage> {
	let key = numeric(&q.manga_key)?;
	let website = format!("https://www.mkzhan.com/{key}/");
	let path = match &q.parent_id {
		Some(id) => format!("reply/?comment_id={}&", numeric(id)?),
		None => "?".to_string(),
	};
	let data = json(
		format!(
			"https://comment.mkzcdn.com/comment/{path}comic_id={key}&page_num={}&page_size=10",
			q.page
		),
		&website,
	)?;
	if count(&data["code"]) != 200 {
		bail!("Comments unavailable");
	}
	let list = data["data"]["list"]
		.as_array()
		.ok_or_else(|| error!("Missing comments"))?;
	let mut comments = Vec::new();
	for row in list {
		let text = value(&row["content"]);
		if text.is_empty() {
			continue;
		}
		let id = if q.parent_id.is_some() {
			value(&row["id"])
		} else {
			value(&row["comment_id"])
		};
		comments.push(Item {
			id,
			text,
			author: value(&row["nickname"]),
			reply_count: if q.parent_id.is_none() {
				count(&row["reply_count"])
			} else {
				0
			},
			..Default::default()
		});
	}
	Ok(CommentPage {
		comments,
		website: Some(website),
		has_more: q.page.saturating_mul(10) < count(&data["data"]["count"]),
	})
}
