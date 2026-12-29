use crate::aidoku_comments::{self, CommentPage, Item, Query};
#[allow(unused_imports)]
use aidoku::imports::{
	html::{Document, Element},
	net::Request,
};
use aidoku::{
	Page, PageDescriptionProvider, Result,
	alloc::{String, Vec, string::ToString},
	prelude::*,
};
#[allow(unused_imports)]
use serde_json::Value;

impl PageDescriptionProvider for crate::SourceType {
	fn get_page_description(&self, page: Page) -> Result<String> {
		aidoku_comments::handle(&page, |query| {
			if query.page == 0 || query.manga_key.is_empty() {
				bail!("Invalid discussion request");
			}
			fetch(query)
		})
		.unwrap_or_else(|| Err(error!("No page description")))
	}
}

#[allow(dead_code)]
fn numeric(key: &str) -> Result<u64> {
	key.parse().map_err(|_| error!("Invalid numeric key"))
}

#[allow(dead_code)]
fn desktop(url: &str) -> Result<Document> {
	Ok(Request::get(url)?.header("User-Agent", "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.5 Safari/605.1.15").html()?)
}

#[allow(dead_code)]
fn field(el: &Element, css: &str) -> String {
	el.select_first(css)
		.and_then(|x| x.text())
		.unwrap_or_default()
}

#[allow(dead_code)]
fn value(v: &Value) -> String {
	match v {
		Value::String(s) => s.clone(),
		Value::Number(n) => n.to_string(),
		_ => String::new(),
	}
}

#[allow(dead_code)]
fn count(v: &Value) -> u32 {
	value(v).parse().unwrap_or_default()
}

#[allow(dead_code)]
fn parent_page(q: &Query) -> Result<u32> {
	match &q.parent_id {
		Some(key) => key
			.split_once(':')
			.and_then(|(page, _)| page.parse().ok())
			.ok_or_else(|| error!("Invalid reply key")),
		None => Ok(q.page),
	}
}

#[allow(dead_code)]
fn json(url: String, referer: &str) -> Result<Value> {
	let raw = Request::get(url)?
		.header("Referer", referer)
		.header("Accept", "application/json")
		.string()?;
	serde_json::from_str(&raw).map_err(|_| error!("Invalid comment response"))
}
