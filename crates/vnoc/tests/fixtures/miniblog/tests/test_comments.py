import pytest

from blog.api.app import call, create_app
from blog.models.post import Post
from blog.store.posts import save_post


def test_create_comment():
    app = create_app()
    save_post(app["store"], Post(1, 1, "Hello", "first post"))
    call(app, "POST", "/comments", {"post_id": 1, "author_id": 2, "message": " nice  one "})
    comments = call(app, "GET", "/comments", {"post_id": 1})
    assert [c["message"] for c in comments] == ["nice one"]


def test_a_comment_needs_its_post():
    app = create_app()
    with pytest.raises(KeyError):
        call(app, "POST", "/comments", {"post_id": 9, "author_id": 2, "message": "hi"})
