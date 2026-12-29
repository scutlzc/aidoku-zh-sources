fn fetch(q: Query) -> Result<CommentPage> {
	let key = numeric(&q.manga_key)?;
	#[cfg(feature = "comments_zerobywns")]
	let base = crate::helper::get_url();
	#[cfg(feature = "comments_zerobyw")]
	let base = "https://www.zerobyw33.com";
	let website = format!("{base}/pc/details/?kuid={key}");
	let data = json(
		format!(
			"{base}/pc/details/index.php?action=get_comments&kuid={key}&page={}",
			q.page
		),
		&website,
	)?;
	let list = data
		.as_array()
		.ok_or_else(|| error!("Missing comment list"))?;
	let mut comments = Vec::new();
	for row in list {
		let text = value(&row["text"]);
		if text.is_empty() {
			continue;
		}
		comments.push(Item {
			id: value(&row["plid"]),
			author: value(&row["username"]),
			text,
			date: Some(value(&row["time"])),
			..Default::default()
		});
	}
	Ok(CommentPage {
		comments,
		website: Some(website),
		has_more: list.len() >= 10,
	})
}
