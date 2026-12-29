fn fetch(q: Query) -> Result<CommentPage> {
	let key = numeric(&q.manga_key)?;
	let page = parent_page(&q)?;
	let api = crate::net::context(None)?;
	let data: Value = api.get(&format!("/forum?mode=manhua&aid={key}&page={page}"))?;
	let mut list = data["list"]
		.as_array()
		.ok_or_else(|| error!("Missing discussion list"))?;
	if let Some(id) = &q.parent_id {
		list = list
			.iter()
			.find(|r| format!("{page}:{}", value(&r["CID"])) == *id)
			.and_then(|r| r["replys"].as_array())
			.ok_or_else(|| error!("Reload comments"))?;
	}
	let mut comments = Vec::new();
	for row in list {
		let body = aidoku::imports::html::Html::parse_fragment(value(&row["content"]))?;
		let text = body
			.select_first("body")
			.and_then(|b| b.text())
			.unwrap_or_default();
		if text.is_empty() {
			continue;
		}
		comments.push(Item {
			id: format!("{page}:{}", value(&row["CID"])),
			author: value(&row["username"]),
			date: Some(value(&row["addtime"])),
			text,
			reply_count: if q.parent_id.is_none() {
				row["replys"].as_array().map_or(0, |r| r.len() as u32)
			} else {
				0
			},
			..Default::default()
		});
	}
	Ok(CommentPage {
		comments,
		website: Some(format!("https://18comic.vip/album/{key}")),
		has_more: q.parent_id.is_none()
			&& !list.is_empty()
			&& page.saturating_mul(10) < count(&data["total"]),
	})
}
