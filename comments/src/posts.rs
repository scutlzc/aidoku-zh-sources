fn fetch(q: Query) -> Result<CommentPage> {
	let key = numeric(&q.manga_key)?;
	#[cfg(feature = "comments_msxhm")]
	let url = crate::helper::manga_url(&crate::helper::base_url(), &key.to_string());
	#[cfg(feature = "comments_freexcomic")]
	let url = format!("https://www.jjmhw13.one/book/{key}");
	let doc = desktop(&url)?;
	let section = doc
		.select_first(".view-comment-main, #comment")
		.ok_or_else(|| error!("Comments unavailable"))?;
	let mut comments = Vec::new();
	for row in section
		.select(".postlist .info, .detail-list-comment-info")
		.into_iter()
		.flatten()
	{
		let text = field(&row, ".content, .detail-list-comment-content");
		if text.is_empty() {
			continue;
		}
		let date = row
			.select_first(".bottom, .detail-list-comment-subtitle")
			.and_then(|d| d.own_text());
		let author = row
			.select_first(".title, .detail-list-comment-title")
			.and_then(|d| d.own_text())
			.unwrap_or_default();
		// data-id identifies the book on some mirrors, not an individual comment.
		comments.push(Item {
			id: format!("{key}:{}", comments.len()),
			author,
			text,
			date,
			..Default::default()
		});
	}
	Ok(CommentPage {
		comments,
		website: Some(url),
		has_more: false,
	})
}
