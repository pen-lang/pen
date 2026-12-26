Feature: Concurrency

  Background:
    Given a file named "pen.json" with:
      """json
      {
        "type": "application",
        "dependencies": {
          "Os": "pen:///os"
        }
      }
      """

  Scenario: Use spawn function
    Given a file named "main.pen" with:
      """pen
      main = \(ctx context) none {
        f = go(\() none { none })

        f()
      }
      """
    When I successfully run `pen build`
    Then I successfully run `./app`

  Scenario: Use spawn function and call its result twice
    Given a file named "main.pen" with:
      """pen
      import Os'Process

      main = \(ctx context) none {
        f = go(\() number { 42 })

        if f() + f() == 84 {
          none
        } else {
          Process'Exit(ctx.Os, 1)
        }
      }
      """
    When I successfully run `pen build`
    Then I successfully run `./app`

  Scenario Outline: Use spawn function with a collection from another module
    Given a file named "Foo.pen" with:
      """pen
      type Foo = <type>

      New = \() Foo {
        <value>
      }
      """
    And a file named "main.pen" with:
      """pen
      import Os'Process

      import 'Foo { Foo }

      main = \(ctx context) none {
        f = go(\() Foo { Foo'New() })

        if size(f()) == 1 {
          none
        } else {
          Process'Exit(ctx.Os, 1)
        }
      }
      """
    When I successfully run `pen build`
    Then I successfully run `./app`

    Examples:
      | type             | value                     |
      | [number]         | [number 1]                |
      | {string: number} | {string: number "foo": 1} |

  Scenario: Use race function
    Given a file named "main.pen" with:
      """pen
      import Os'Process

      main = \(ctx context) none {
        xs = race([[none] [none none]])

        if [x, ...xs] = xs {
          x()
        } else {
          Process'Exit(ctx.Os, 1)
        }
      }
      """
    When I successfully run `pen build`
    Then I successfully run `./app`

  Scenario: Use race function with multiple lists
    Given a file named "main.pen" with:
      """pen
      import Os'Process

      main = \(ctx context) none {
        xs = race([[none] [none none], [none none]])

        if [x, ...xs] = xs {
          x()
        } else {
          Process'Exit(ctx.Os, 1)
        }
      }
      """
    When I successfully run `pen build`
    Then I successfully run `./app`

  Scenario: Use race function to get the first result
    Given a file named "main.pen" with:
      """pen
      import Os'Context { Context }
      import Os'Process
      import Os'Time

      main = \(ctx context) none {
        xs = race([[boolean]
          [boolean (\() boolean { loop(ctx.Os) false })()],
          [boolean true],
        ])

        if [x, ...xs] = xs {
          if x() {
            none
          } else {
            Process'Exit(ctx.Os, 1)
          }
        } else {
          Process'Exit(ctx.Os, 1)
        }
      }

      loop = \(ctx Context) none {
        Time'Sleep(ctx, 1)
        loop(ctx)
      }
      """
    When I successfully run `pen build`
    Then I successfully run `./app`

  Scenario: Use race function and get all elements
    Given a file named "main.pen" with:
      """pen
      import Os'Process

      main = \(ctx context) none {
        xs = race([[none] [none none], [none none]])

        if xs == [none none, none] {
          none
        } else {
          Process'Exit(ctx.Os, 1)
        }
      }
      """
    When I successfully run `pen build`
    Then I successfully run `./app`
