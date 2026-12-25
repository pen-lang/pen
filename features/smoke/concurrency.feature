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

  Scenario Outline: Use records in tasks of a spawn function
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

  Scenario Outline: Use records in tasks of a race function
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
        x number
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
          run(update(ctx, bar{foo: Foo'New(0), x: 0})) + sum(ctx, n - 1)
        }
      }

      update = \(ctx Context, x bar) bar {
        f = go(\() number { x.x })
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
