fn fetch(q: Query) -> Result<CommentPage> {
	let url = crate::helper::manga_url(&q.manga_key);
	let doc = crate::helper::fetch_html(&url)?;
	let list = doc
		.select_first(".wpd-thread-list")
		.ok_or_else(|| error!("Comment thread unavailable"))?;
	let mut comments = Vec::new();
	for row in list.select(".wpd-comment").into_iter().flatten() {
		let Some(id) = row.attr("id") else { continue };
		let text = field(&row, ".wpd-comment-text");
		if text.is_empty() {
			continue;
		}
		comments.push(Item {
			id,
			author: field(&row, ".wpd-comment-author"),
			text,
			date: row
				.select_first(".wpd-comment-date")
				.and_then(|d| d.attr("title").or_else(|| d.text())),
			..Default::default()
		});
	}
	Ok(CommentPage {
		comments,
		website: Some(url),
		has_more: false,
	})
}
