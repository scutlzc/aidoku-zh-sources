fn fetch(q: Query) -> Result<CommentPage> {
	let key = numeric(&q.manga_key)?;
	let base = crate::net::base_url()?;
	let page = parent_page(&q)?;
	let website = format!("{base}/comment-index-aid-{key}.html");
	let url = if page == 1 {
		website.clone()
	} else {
		format!("{base}/?ctl=comment&act=frag&aid={key}&sort=hot&page={page}")
	};
	let doc = crate::net::request(&url)?
		.header("Referer", &website)
		.html()?;
	if doc.select_first("#plList, .plItem, .plEmpty").is_none() {
		bail!("Comments unavailable");
	}
	let mut comments = Vec::new();
	let mut total = 0;
	for row in doc.select(".plItem").into_iter().flatten() {
		total += 1;
		let id = format!(
			"{page}:{}",
			row.attr("data-id")
				.ok_or_else(|| error!("Missing comment id"))?
		);
		let replies = row
			.select(".plReFull .plRe")
			.filter(|x| !x.is_empty())
			.or_else(|| row.select(".plReHot .plRe"));
		if let Some(parent) = &q.parent_id {
			if *parent != id {
				continue;
			}
			for reply in replies.into_iter().flatten() {
				let text = field(&reply, ".plText");
				if text.is_empty() {
					continue;
				}
				comments.push(Item {
					id: reply
						.attr("data-id")
						.ok_or_else(|| error!("Missing reply id"))?,
					author: field(&reply, ".plName"),
					date: Some(field(&reply, ".plTime")),
					text,
					..Default::default()
				});
			}
		} else {
			let text = field(&row, ".plText");
			if text.is_empty() {
				continue;
			}
			comments.push(Item {
				id,
				author: field(&row, ".plName"),
				date: Some(field(&row, ".plTime")),
				text,
				reply_count: replies.map_or(0, |r| r.size() as u32),
				..Default::default()
			});
		}
	}
	Ok(CommentPage {
		comments,
		website: Some(website),
		has_more: q.parent_id.is_none() && total >= 10,
	})
}
