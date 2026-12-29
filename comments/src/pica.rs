fn fetch(q: Query) -> Result<CommentPage> {
	let key = q.parent_id.as_ref().unwrap_or(&q.manga_key);
	if key.is_empty() || !key.bytes().all(|b| b.is_ascii_hexdigit()) {
		bail!("Invalid comic or comment id");
	}
	let path = if q.parent_id.is_some() {
		format!("comments/{key}/childrens")
	} else {
		format!("comics/{key}/comments")
	};
	let url = format!("https://picaapi.picacomic.com/{path}?page={}", q.page);
	#[cfg(feature = "comments_manhuabika")]
	let response = crate::helper::get_json(url)?;
	#[cfg(feature = "comments_picacomic")]
	let response: Value =
		crate::net::create_request(url, aidoku::imports::net::HttpMethod::Get, None)?
			.json_owned()?;
	let data = &response["data"]["comments"];
	let list = data["docs"]
		.as_array()
		.ok_or_else(|| error!("请先在图源设置登录或重新登录"))?;
	let mut comments = Vec::new();
	for row in list {
		let text = value(&row["content"]);
		if text.is_empty() {
			continue;
		}
		comments.push(Item {
			id: value(&row["_id"]),
			author: value(&row["_user"]["name"]),
			text,
			date: Some(value(&row["created_at"])),
			reply_count: if q.parent_id.is_none() {
				count(&row["commentsCount"])
			} else {
				0
			},
			..Default::default()
		});
	}
	Ok(CommentPage {
		comments,
		website: None,
		has_more: q.page < count(&data["pages"]),
	})
}
