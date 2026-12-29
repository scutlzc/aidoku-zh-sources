fn fetch(q: Query) -> Result<CommentPage> {
	let key = numeric(&q.manga_key)?;
	let base = crate::settings::get_base_url();
	let website = format!("{base}comic/{key}/");
	let data = json(
		format!(
			"{base}tools/submit_ajax.ashx?action=comment_list&book_id={key}&page_index={}",
			q.page
		),
		&website,
	)?;
	let ids = data["commentIds"]
		.as_array()
		.ok_or_else(|| error!("Missing comment ids"))?;
	let mut comments = Vec::new();
	for thread in ids {
		let mut keys = thread.as_str().unwrap_or_default().split(',');
		let id = keys.next().ok_or_else(|| error!("Invalid comment id"))?;
		let row = &data["comments"][id];
		let mut text = value(&row["content"]);
		if text.is_empty() {
			continue;
		}
		if let Some(parent) = keys.next() {
			let name = value(&data["comments"][parent]["user_name"]);
			if !name.is_empty() {
				text = format!("@{name} {text}");
			}
		}
		comments.push(Item {
			id: id.to_string(),
			author: value(&row["user_name"]),
			text,
			date: Some(value(&row["add_time"])),
			..Default::default()
		});
	}
	Ok(CommentPage {
		comments,
		website: Some(website),
		has_more: q.page.saturating_mul(30) < count(&data["total"]),
	})
}
