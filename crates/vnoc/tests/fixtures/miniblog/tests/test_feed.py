import json
from pathlib import Path

from blog.feed import build_feed, rank_posts
from blog.models.post import Post
from blog.store.memory import MemoryStore
from blog.store.posts import save_post


def test_rank_posts():
    short, long, same = Post(1, 1, "a", "xx"), Post(2, 1, "b", "xxxx"), Post(3, 1, "c", "xx")
    assert [p.id for p in rank_posts([short, long, same])] == [2, 3, 1]


def test_build_feed():
    store = MemoryStore()
    save_post(store, Post(1, 1, "short", "a short post"))
    save_post(store, Post(2, 1, "long", "a much longer post, longer than the excerpt is"))
    snapshot = Path(__file__).parent / "snapshots" / "feed.json"
    assert build_feed(store) == json.loads(snapshot.read_text())
