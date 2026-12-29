fn fetch(q: Query) -> Result<CommentPage> {
	#[cfg(any(feature = "comments_noyacg", feature = "comments_noyacg2"))]
	use crate::helpers::{api_get, fetch_json, get_adult_mode};
	let key = numeric(&q.manga_key)?;
	let path = match &q.parent_id {
		Some(id) => format!("comment/{}/replies", numeric(id)?),
		None => "comments".to_string(),
	};
	let url = format!("/api/v4/comment/book/{key}/{path}?page={}", q.page);
	#[cfg(feature = "comments_noy1")]
	let response: Value =
		discussion_request(Request::get(format!("https://noymanga.com{url}"))?)?.json_owned()?;
	#[cfg(any(feature = "comments_noyacg", feature = "comments_noyacg2"))]
	let response: Value = fetch_json(|| api_get(&url, get_adult_mode()))?;
	let data = response.get("data").unwrap_or(&response);
	let list = data[if q.parent_id.is_some() {
		"replies"
	} else {
		"comments"
	}]
	.as_array()
	.ok_or_else(|| error!("Comments unavailable"))?;
	let mut comments = Vec::new();
	for row in list {
		let text = value(&row["content"]);
		if text.is_empty() {
			continue;
		}
		comments.push(Item {
			id: value(&row["cid"]),
			text,
			author: value(&row["username"]),
			date: Some(value(&row["time"])),
			reply_count: if q.parent_id.is_none() {
				count(&row["reply_num"])
			} else {
				0
			},
			..Default::default()
		});
	}
	Ok(CommentPage {
		comments,
		website: Some(format!("https://noymanga.com/manga/{key}")),
		has_more: data["over"] == false,
	})
}
