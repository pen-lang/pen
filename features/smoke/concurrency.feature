Feature: Concurrency

  Background:
    Given a file named "pen.json" with:
      """json
      {
        "type": "application",
        "dependencies": {
          "Core": "pen:///core",
          "Os": "pen:///os"
        }
      }
      """
    And a file named "Foo.pen" with:
      """pen
      import Core'Number

      type Foo {
        X number
        Y number
      }

      New = \(x number) Foo {
        Foo{X: x, Y: 1}
      }

      Copy = \(x Foo, n number) [Foo] {
        [Foo share(x, 100) for _ in Number'Range(1, n)]
      }

      Sum = \(xs [Foo]) number {
        sum(xs, 0)
      }

      share = \(x Foo, n number) Foo {
        if n == 0 {
          x
        } else {
          if [x, ..._] = [Foo x, x] {
            share(x(), n - 1)
          } else {
            x
          }
        }
      }

      sum = \(xs [Foo], n number) number {
        if [x, ...xs] = xs {
          y = x()

          sum(xs, n + y.X + y.Y)
        } else {
          n
        }
      }
      """

  Scenario Outline: Use spawn function with a record
    Given a file named "main.pen" with:
      """pen
      import Os'Process

      import 'Foo

      main = \(ctx context) none {
        x = Foo'New(1)

        f = go(\() number { Foo'Sum(Foo'Copy(<record>, 2000)) })
        g = go(\() number { Foo'Sum(Foo'Copy(<record>, 2000)) })
        h = go(\() number { Foo'Sum(Foo'Copy(<record>, 2000)) })
        i = go(\() number { Foo'Sum(Foo'Copy(<record>, 2000)) })

        if f() + g() + h() + i() == 16000 {
          none
        } else {
          Process'Exit(ctx.Os, 1)
        }
      }
      """
    When I successfully run `pen build`
    Then I successfully run `./app`

    Examples:
      | record     |
      | x          |
      | Foo'New(1) |

  Scenario: Use spawn function and share its result among tasks
    Given a file named "main.pen" with:
      """pen
      import Os'Process

      import 'Foo { Foo }

      main = \(ctx context) none {
        if run(1000) == 8000 {
          none
        } else {
          Process'Exit(ctx.Os, 1)
        }
      }

      run = \(n number) number {
        if n == 0 {
          0
        } else {
          compute() + run(n - 1)
        }
      }

      compute = \() number {
        f = go(\() Foo { Foo'New(1) })
        g = go(\() number { sum(f()) })
        h = go(\() number { sum(f()) })

        g() + h() + Foo'Sum(race([[Foo] [Foo f()], [Foo f()]]))
      }

      sum = \(x Foo) number {
        x.X + x.Y
      }
      """
    When I successfully run `pen build`
    Then I successfully run `./app`

  Scenario Outline: Use race function with a record
    Given a file named "main.pen" with:
      """pen
      import Os'Process

      import 'Foo { Foo }

      main = \(ctx context) none {
        x = Foo'New(1)

        xs = race([[Foo]
          Foo'Copy(<record>, 2000),
          Foo'Copy(<record>, 2000),
          Foo'Copy(<record>, 2000),
          Foo'Copy(<record>, 2000),
        ])

        if Foo'Sum(xs) == 16000 {
          none
        } else {
          Process'Exit(ctx.Os, 1)
        }
      }
      """
    When I successfully run `pen build`
    Then I successfully run `./app`

    Examples:
      | record     |
      | x          |
      | Foo'New(1) |

  Scenario: Update a record used in a finished task
    Given a file named "main.pen" with:
      """pen
      import Os'Context { Context }
      import Os'Process
      import Os'Time

      import 'Foo { Foo }

      type bar {
        foo Foo
        value number
      }

      main = \(ctx context) none {
        if sum(ctx.Os, 10) == 40000 {
          none
        } else {
          Process'Exit(ctx.Os, 1)
        }
      }

      sum = \(ctx Context, n number) number {
        if n == 0 {
          0
        } else {
          run(update(ctx, bar{foo: Foo'New(0), value: 0})) + sum(ctx, n - 1)
        }
      }

      update = \(ctx Context, x bar) bar {
        f = go(\() number { x.value })
        _ = f()
        _ = Time'Sleep(ctx, 10)

        bar{...x, foo: Foo'New(1)}
      }

      run = \(x bar) number {
        f = go(\() number { Foo'Sum(Foo'Copy(x.foo, 500)) })
        g = go(\() number { Foo'Sum(Foo'Copy(x.foo, 500)) })
        h = go(\() number { Foo'Sum(Foo'Copy(x.foo, 500)) })
        i = go(\() number { Foo'Sum(Foo'Copy(x.foo, 500)) })

        f() + g() + h() + i()
      }
      """
    When I successfully run `pen build`
    Then I successfully run `./app`

  Scenario: Synchronize a record created in a task of a race function
    Given a file named "count.c" with:
      """c
      double _reference_count(long *pointer) { return pointer[-1]; }
      """
    And a file named "pen-ffi.sh" with:
      """sh
      #!/bin/sh

      set -e

      shift 2

      cd $(dirname $0)
      cc -c count.c
      ar -rc $1 count.o
      """
    And I successfully run `chmod +x pen-ffi.sh`
    And a file named "main.pen" with:
      """pen
      import Os'Process

      import 'Foo { Foo }

      import foreign "c" _reference_count \(Foo) number

      main = \(ctx context) none {
        if [x, ..._] = race([[Foo] [Foo Foo'New(y()) for y in [number 1]]]) {
          if _reference_count(x()) < 0 {
            none
          } else {
            Process'Exit(ctx.Os, 1)
          }
        } else {
          Process'Exit(ctx.Os, 1)
        }
      }
      """
    When I successfully run `pen build`
    Then I successfully run `./app`
