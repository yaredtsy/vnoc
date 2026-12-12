from blog.api.app import call, create_app


def test_create_app_registers_every_router():
    app = create_app()
    assert {"/posts", "/posts/find", "/comments"} <= {path for _, path in app["routes"]}
    assert call(app, "GET", "/comments", {"post_id": 1}) == []
