# Changelog

## Unreleased

A claim is renewed for as long as it was taken. Before, each renewal used the project's default, so a claim taken for two hours was cut to 15 minutes.

## 0.1.0

First release, with asd 0.1.0. asd's tools, context before each prompt, claim renewal, and it keeps going until the goal's checks pass. Tokens and cost are recorded as numbers while the agent works, with `asd usage`. The footer shows when the work is due, if an SLA covers it.
