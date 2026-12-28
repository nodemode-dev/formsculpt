from app.core import window_key
from app.services import events, form_patina_routes, patina

router = form_patina_routes.make_router(window_key.require, patina.unavailable, lambda job: events.publish("patina.job", **job))
