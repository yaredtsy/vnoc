from blog.api.app import call, create_app
from blog.store.posts import search_posts


def new_post(app, title="Hello", body="  first   post "):
    return call(app, "POST", "/posts", {"author_id": 1, "title": title, "body": body})


def test_create_post():
    app = create_app()
    post = new_post(app)
    assert post["id"] == 1
    assert post["body"] == "first post"


def test_update_post():
    app = create_app()
    new_post(app)
    post = call(app, "PUT", "/posts", {"id": 1, "body": "second  post"})
    assert post["body"] == "second post"
    assert post["title"] == "Hello"


def test_show_post():
    app = create_app()
    new_post(app)
    assert call(app, "GET", "/posts", {"id": 1}) == {"id": 1, "title": "Hello", "body": "first post"}


def test_search_posts():
    app = create_app()
    new_post(app)
    new_post(app, "Other", "another one")
    assert [p.id for p in search_posts(app["store"], "first")] == [1]
    assert [p["id"] for p in call(app, "GET", "/posts/find", {"word": "one"})] == [2]
