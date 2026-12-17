# Model-based testing and state machines

Berreta Futura · 2026-12-01 · GUIDE · David Khourshid, John Hughes

[Article](https://berreta.franleplant.com/025/model-based-testing-and-state-machines/) · [Issue 25](https://berreta.franleplant.com/025/index.md)

- [The gap it fills](https://berreta.franleplant.com/025/model-based-testing-and-state-machines/#section-the-gap-it-fills)
- [State machines in plain words](https://berreta.franleplant.com/025/model-based-testing-and-state-machines/#section-state-machines-in-plain-words)
- [From model to tests](https://berreta.franleplant.com/025/model-based-testing-and-state-machines/#section-from-model-to-tests)
- [What a green run is green about](https://berreta.franleplant.com/025/model-based-testing-and-state-machines/#section-what-a-green-run-is-green-about)
- [Strengths and weaknesses](https://berreta.franleplant.com/025/model-based-testing-and-state-machines/#section-strengths-and-weaknesses)
- [Models and proofs](https://berreta.franleplant.com/025/model-based-testing-and-state-machines/#section-models-and-proofs)
- [When to reach for it](https://berreta.franleplant.com/025/model-based-testing-and-state-machines/#section-when-to-reach-for-it)
- [Why it matters with coding agents](https://berreta.franleplant.com/025/model-based-testing-and-state-machines/#section-why-it-matters-with-coding-agents)

Model-based testing means you describe how a feature should behave as a state machine and let a tool write the tests. A state machine is a list of the situations the feature can be in and the actions that move it from one to another. The tool walks every route through that list, performs each route's actions on your real app, and checks after each step that the app is where the model says it should be. One model serves as the specification, the documentation and the test generator. It catches bugs that depend on the order of events, such as retrying after a declined card, which tests written one feature at a time tend to miss. The cost is the model itself. Someone has to write it, and someone has to keep it faithful to what the product is meant to do.

## The gap it fills

Every integration or end-to-end test has the same shape. Check the app looks right, do something, check again. David Khourshid notes this is the familiar given-when-then pattern: a starting condition, an action, an expected result.

Hand-written tests cover the sequences their authors thought of. Stately's documentation gives a checkout flow as the example. One test covers a successful payment and another covers a declined card. Both pass, yet retrying after a decline leaves the checkout stuck. Nobody wrote that test because nobody pictured that order of events.

## State machines in plain words

A **state** is a situation the feature can be in, such as "ready" or "declined." An **event** is something that happens, such as a click or a payment response. A **transition** is a rule saying that event X, in state A, moves the feature to state B. A **final state** is one the flow never leaves. Drawn out, the states are dots and the transitions are arrows between them, which mathematicians call a **directed graph**.

Here is Stately's checkout model, written with XState, a JavaScript library for state machines:

```js
import { createMachine } from 'xstate';

export const checkoutModel = createMachine({
  id: 'checkout',
  initial: 'ready',
  states: {
    ready:    { on: { PAY: { target: 'paying' }, CANCEL: { target: 'cancelled' } } },
    paying:   { on: { PAYMENT_SUCCEEDED: { target: 'paid' },
                      PAYMENT_DECLINED:  { target: 'declined' } } },
    declined: { on: { RETRY: { target: 'paying' }, CANCEL: { target: 'cancelled' } } },
    paid:      { type: 'final' },
    cancelled: { type: 'final' },
  },
});
```

The model also records what is not allowed. From `paying`, there is no `CANCEL` arrow, so cancelling while a payment is pending is forbidden.

Khourshid insists that this machine exists only for testing. It describes what the user expects, not how the code works. The app need not be built with state machines at all.

## From model to tests

The tool generates **paths**: routes of arrows from the start to some state, like a route on a map. A **simple path** never visits the same state twice. A **shortest path** is the shortest of those. Each step of a path is mapped onto a real action and a real check against the app. Khourshid's small feedback app, with four states, produced nine tests from its model.

To run the paths you need a **system under test**, which is the real app or a piece of it. Stately's example connects the checkout to the model like this:

```js
const sut = {
  create() {
    const checkout = createCheckout();
    const actions = {
      PAY: () => checkout.pay(),
      PAYMENT_SUCCEEDED: () => checkout.resolvePayment(),
      PAYMENT_DECLINED: () => checkout.declinePayment(),
      RETRY: () => checkout.retry(),
      CANCEL: () => checkout.cancel(),
    };
    return {
      send: (event) => actions[event.type](),
      read: () => checkout.status(),
    };
  },
  projectModel: (snapshot) => snapshot.value,
};
```

`create` builds a fresh checkout for each path. `send` turns a model event into a real call. `read` asks the app what state it is in, and `projectModel` picks the value from the model to compare against it. If `retry()` leaves the checkout in `declined`, the test fails at `RETRY` and reports the sequence that led there.

You can also demand particular sequences and full coverage:

```js
const { coverage } = await testPaths(checkoutModel, {
  cover: {
    requirements: {
      'payment succeeds after a retry': [
        ({ event }) => event.type === 'PAYMENT_DECLINED',
        ({ event }) => event.type === 'RETRY',
        ({ event }) => event.type === 'PAYMENT_SUCCEEDED',
      ],
    },
  },
  sut,
});
assertTestCoverage(coverage, { transitions: 1 });
```

That requirement matters. A shortest path to `paid` skips `RETRY`, because the first payment can simply succeed.

A second check covers events the model rejects. With `checkUnhandled: { PAY: true, CANCEL: true }`, the runner fires those events in states where the model has no arrow for them and checks that the status does not change. If `cancel()` wrongly cancels a pending payment, the test fails at `PAY → CANCEL`.

## What a green run is green about

A passing run says that on every generated path, after every step, the value `read` returned matched the model. Coverage says which modeled transitions were taken.

Stately is explicit about the limits. Transition coverage "cannot tell you whether a rule is missing or whether every event order or input value works." Several things fall outside the check:

- **Missing rules.** If the model omits a behaviour, no path tests it.
- **Untried orders.** Simple paths assume no state is visited twice. Khourshid notes that revisits "might be a valid thing to test for in the future."
- **Untried inputs.** Payloads are tested only where you list them, for example through `cases`.
- **Unobserved effects.** The in-memory example reads only status. If a retry must never charge twice, you must also read the number of recorded charges.
- **Anything the model leaves out,** such as the real payment provider's callback reaching your server.

If the model is wrong, a green run only proves the app shares the mistake. A test can only be as true as the map it walks.

## Strengths and weaknesses

Strengths:

- It covers sequences of events, which is where per-feature tests are thinnest.
- Adding one transition adds every path that uses it, reusing the event handlers and checks already written. Khourshid shows a one-line change to the model updating every affected test.
- The diagram works as documentation that someone who knows the requirements can review.

Weaknesses:

- The model is an up-front cost, and learning state machines is part of it.
- Simple paths can grow exponentially in number. Khourshid suggests switching to shortest paths or simplifying the model, and notes that too many tests can signal an overly complex model or app.
- You must reset the app between paths, wait for the interface to update, and control dependencies that would make results unpredictable.

## Models and proofs

Stately's documentation separates two activities. Formal verification proves that a model or program satisfies a property, for example that no reachable state has two successful charges. A proof holds only under its assumptions about the browser, the network and the payment provider, none of which has a formal specification. Model-based testing runs the real app against the same model and checks whether those assumptions hold. The suggestion is to use both: prove the property on the model, then generate tests showing the running app follows it.

## When to reach for it

Use it when the order of events matters: checkouts, sign-up flows, wizards, anything with retries, cancels or back buttons. Unit tests remain the better tool for isolated rules, such as how a discount is calculated. A good starting point is a workflow that already has several end-to-end tests. To keep CI time down, Stately suggests generating most paths against a fast API or component and running a smaller set through the browser.

## Why it matters with coding agents

Code written by an agent still has states and transitions. They are implicit, scattered across handlers and flags, and nobody has written them down. An agent working on that code can produce any behaviour the code allows, which is far more than anyone intended. An explicit model draws the boundary. It lists what may happen in each state, and `checkUnhandled` checks that nothing else does.

Stately suggests letting an agent draft the first model from your tests and requirements, with two conditions. Ask it to list the evidence for each transition and to flag rules the tests leave open. Then review the diagram with someone who knows the intended behaviour. If the agent reads only the implementation, "it can copy a bug into the model and make the two agree." The model is useful only if it comes from what the product should do, not from what the code already does.

## Original sources

- [Model-Based Testing in React with State Machines](https://css-tricks.com/model-based-testing-in-react-with-state-machines/) · 2019-09-04
- [Model-based testing](https://stately.ai/docs/model-based-testing)
- [How to Specify It!: A Guide to Writing Properties of Pure Functions](https://research.chalmers.se/publication/517894/file/517894_Fulltext.pdf)
