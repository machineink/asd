# asd-server

A read-only web view of an [asd](https://github.com/machineink/asd) project, with a JSON API and a Prometheus endpoint. It answers one question first: is delivery on target, and if not, where?

```bash
asd-server                # in a project, then open http://127.0.0.1:7337
```

It listens on this machine only and cannot change anything. Anyone with an account on the machine can read it.
