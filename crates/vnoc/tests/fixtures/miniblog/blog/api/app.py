from blog.api.comments import comments_router
from blog.api.posts import posts_router
from blog.store.memory import MemoryStore


def register(app, router):
    app["routes"].update(router(app["store"]))


def create_app(store=None):
    app = {"store": store if store is not None else MemoryStore(), "routes": {}}
    register(app, posts_router)
    register(app, comments_router)
    return app


def call(app, method, path, data=None):
    return app["routes"][(method, path)](data or {})
