import assert from "node:assert/strict";
import { test } from "node:test";
import { decide, type Loop, type Seen } from "../src/settle.ts";

const fail = { passed: false, failure: "Check `make` did not pass (exit 1).", needsPerson: [] };
const pass = { passed: true, failure: "", needsPerson: [] };
const seen = (o: Partial<Seen> = {}): Seen => ({ goal: "g-1", held: "t-1", others: 0, closed: false, tree: "a", clean: true, ...o });
const fresh: Loop = { tries: 0 };
const says = (o: Partial<Seen>, l = fresh) => {
  const n = decide(l, seen(o), 3);
  assert.equal(n.do, "continue", JSON.stringify(n));
  return n.do === "continue" ? n.say : "";
};

test("a failed check sends the agent back with the failure", () => {
  assert.match(says({ checks: fail }), /exit 1[\s\S]*Do not weaken/);
});
test("passing but uncommitted is not finished", () => {
  assert.match(says({ checks: pass, clean: false }), /uncommitted[\s\S]*close t-1/);
  assert.match(says({ checks: pass, clean: false, held: undefined }), /asd_check on g-1/);
});
test("finished work still has to be closed", () => {
  assert.match(says({ checks: pass }), /still hold t-1/);
  assert.match(says({ checks: pass, held: undefined }), /Close it with asd_close/);
});
test("while other work remains, only the held task matters", () => {
  assert.match(says({ others: 2 }), /still hold t-1/);
  assert.equal(decide(fresh, seen({ others: 2, held: undefined }), 3).do, "settle");
});
test("a closed goal is done", () => {
  assert.deepEqual(decide(fresh, seen({ closed: true, held: undefined }), 3), { do: "settle" });
});
test("a question for a person does not send the agent back", () => {
  const n = decide(fresh, seen({ held: undefined, checks: { ...pass, needsPerson: ["k-9"] } }), 3);
  assert.deepEqual(n, { do: "settle", tell: "g-1 needs a person: asd check pass g-1 k-9" });
});
test("it stops when an attempt changed nothing", () => {
  const last = seen({ checks: fail });
  const n = decide({ tries: 1, last }, seen({ checks: fail }), 3);
  assert.equal(n.do, "wait");
  assert.match(n.do === "wait" ? n.reason : "", /changed nothing[\s\S]*exit 1/);
  assert.equal(decide({ tries: 1, last }, seen({ checks: fail, tree: "b" }), 3).do, "continue");
});
test("it stops after the last attempt, and tells a person when nothing is held", () => {
  const l = { tries: 3, last: seen({ tree: "old" }) };
  assert.equal(decide(l, seen({ checks: fail }), 3).do, "wait");
  const n = decide(l, seen({ checks: fail, held: undefined }), 3);
  assert.ok(n.do === "settle" && n.tell?.includes("after 3 more attempts"));
});
