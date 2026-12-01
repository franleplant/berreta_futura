---
source_ids:
- model-based-testing-in-react-with-state-machines-23c41f3f
- model-based-testing-2cd8ca80
- how-to-specify-it-a-guide-to-writing-properties-276f05cc
content_mode: guide
label: GUIDE
---

Model-based testing means you write down how a feature should behave, as a small state machine, and let a tool turn that description into tests. The tool walks the machine's paths, drives the real app through the same events, and checks after each step that the app is where the model says it should be. You stop writing scenarios one at a time. You maintain one model, and the scenarios follow from it. It is strongest where the order of events matters, and it costs you the work of building the model and keeping it true.

## The state machine

A **state machine** is a list of the situations a feature can be in (**states**), the things that can happen (**events**), and the rule for which event moves you from which state to which (**transitions**). One state is the **initial** state. Some may be **final**, meaning nothing happens after them.

Drawn out, it is a **directed graph**: states are the dots, transitions are the arrows. David Khourshid, writing in 2019, used a feedback widget. It asks "How was your experience?" Clicking "Good" leads to a thanks screen; clicking "Bad" leads to a form; submitting the form leads to thanks; closing from any screen ends it. In XState, a JavaScript library for state machines, that is:

```javascript
question: { on: { CLICK_GOOD: 'thanks', CLICK_BAD: 'form', CLOSE: 'closed' } },
form:     { on: { SUBMIT: 'thanks', CLOSE: 'closed' } },
thanks:   { on: { CLOSE: 'closed' } },
closed:   { type: 'final' }
```

Khourshid stresses that this machine exists only for testing. The app need not be built with state machines. The model describes what the user expects, not how the code works.

## From model to tests

Every end-to-end test already has the same shape: check the app looks right, do something, check it looks right again. The model supplies all three parts.

A **path** is a route through the graph from the initial state to some target, such as `question → CLICK_BAD → form → SUBMIT → thanks`. A **simple path** never visits the same state twice. A **shortest path** is the shortest of those. The tool enumerates them the way a map service lists routes between two places.

To make a path runnable, you attach two kinds of code. For each state, a check that the app is really in it ("the question screen is visible"). For each event, an action that makes it happen ("click the Good button"). Running a path then means: check the state, fire the event, repeat, and finally check the target state.

From four states and six transitions, Khourshid's setup generated nine tests. Change one arrow in the model and every affected test changes with it. He reports that this approach improved efficiency on customer projects at Microsoft, where the generated tests showed at once which flows a new feature had touched.

The same model can drive different harnesses. Swap the checks and actions from a component-testing library to a real browser, and the paths stay the same.

## A worked checkout

Stately's documentation uses a checkout. A payment can succeed or be declined. After a decline, the customer can retry or cancel.

```javascript
const checkoutModel = createMachine({
  initial: 'ready',
  states: {
    ready:     { on: { PAY: { target: 'paying' }, CANCEL: { target: 'cancelled' } } },
    paying:    { on: { PAYMENT_SUCCEEDED: { target: 'paid' },
                       PAYMENT_DECLINED:  { target: 'declined' } } },
    declined:  { on: { RETRY: { target: 'paying' }, CANCEL: { target: 'cancelled' } } },
    paid:      { type: 'final' },
    cancelled: { type: 'final' },
  },
});
```

The **system under test** (SUT), the real thing being checked, is connected through two functions: `send`, which maps each event to a call on the app, and `read`, which reports the app's current status. After every step, the runner compares what `read` returns with the model's state.

The example points at a familiar trap. You might write one test for a successful payment and one for a declined card. Both pass, and retrying after a decline still leaves the checkout stuck. Nobody wrote the test for "decline, then retry, then succeed", because nobody thought of it. The model makes that sequence a path, and a path becomes a test.

Two further checks in Stately's beta tooling are worth knowing. You can demand coverage of specific sequences, such as "payment succeeds after a retry", because a shortest path to `paid` would otherwise skip `RETRY`. And you can test what the model forbids: a `checkUnhandled` run fires events the model does not accept in a given state and confirms the app's status does not change. If `cancel()` wrongly cancels a pending payment, that run fails at `PAY → CANCEL`.

## Green about what

A passing suite says the app agreed with the model on every path the tool chose. That is all it says.

Stately's documentation is precise here. Transition coverage tells you which modeled transitions the tests took. It cannot tell you whether a rule is missing, or whether every event order or input value works. A model with no arrow for "cancel while paying" will never test cancelling while paying. A checker that reads only the status string will not notice a double charge unless you add the count of charges to what it reads.

So the guarantee has the shape of the model. Where the model is silent, the tests are silent.

## The same idea, without the screens

John Hughes reaches the same place from property-based testing of pure functions, functions whose output depends only on their input. His example is a binary search tree used as a key–value map.

He borrows an idea from Hoare's 1972 work on proving data representations correct. Choose an **abstraction function** that maps the real structure to a simpler one; here, `toList` turns a tree into a sorted list of key–value pairs. Then, for each operation, require that two routes agree: do the real operation and abstract the result, or abstract first and do the simple operation on the list. Hughes calls the simple representation the **model**, a reference implementation with a much simpler representation.

His first attempt failed, and the failure was instructive. He used the standard list insert as the model of tree insert. The tree replaces an existing key; the list insert adds a duplicate. The test caught the model being wrong, not the code. Once corrected, one property per operation made a complete specification of the API.

His warning about cost applies to state machines too. A model may be expensive to build, or may resemble the implementation more than is healthy. A model that copies the code will share its bugs.

## What it costs

**The model is up-front work.** You must understand state machines and sometimes statecharts (state machines with nesting and parallel regions). You must reset the app between paths, decide what to read, and pin down anything that makes runs unpredictable, such as clocks or third-party services.

**Paths multiply.** Khourshid notes that simple paths can grow exponentially. Each is a real way a user can move through the app, but many will be near-duplicates. You can limit them with shortest paths or by refactoring the model; he adds that too many tests can signal an overly complex model, or app. Stately suggests generating most paths against a fast API or component and sending a smaller set through the browser.

**The model must stay honest.** It is the spec. If it drifts from what the product should do, the tests confirm the drift.

## Proofs and tests

**Formal verification** proves that a model or program satisfies a property: for instance, that no reachable state holds two successful charges. Stately's documentation points out that such a proof holds only under its assumptions about the browser, the payment provider, the network, and every other unspecified part. Model-based testing runs the real app against the same model and checks whether those assumptions hold. Prove the property on the model; test that the running app follows the model. The two do different jobs and combine well.

## When to reach for it

Use it when the order of events changes the outcome: wizards, checkouts, retries, sessions, anything with "after X, the user may Y". Keep unit tests for rules you can check alone, such as computing a discount. Keep a few targeted end-to-end tests for what the model leaves out, such as a real payment callback reaching your server.

To convert an existing suite, Stately's advice is to start with one workflow that already has several tests. Read their steps for states that change what the user can do next. Reuse the helpers as event handlers, turn repeated assertions into state checks, and retire old tests only after the generated suite makes their assertions.

## Agents

Code written by an agent has states and transitions that nobody wrote down, and an agent acting on a system can produce sequences nobody listed. An explicit model draws a boundary around that behaviour. It names the states that exist, the moves allowed between them, and the moves that must do nothing, and the generated tests check the boundary on every path.

The model is the spec and the test generator in one; that is the whole trick.

Stately's documentation adds a caution for anyone asking an agent to write the model. An agent can draft one from your tests and requirements, and should list the evidence for each transition and flag the rules the tests leave open. If it reads only the implementation, it can copy a bug into the model, and the two will agree. Someone who knows the intended behaviour has to review the diagram.
