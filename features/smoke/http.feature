Feature: HTTP

  Background:
    Given a file named "pen.json" with:
      """json
      {
        "type": "application",
        "dependencies": {
          "Http": "pen:///http",
          "Os": "pen:///os"
        }
      }
      """

  Scenario: Serve concurrent requests
    Given a file named "main.pen" with:
      """pen
      import Http'Request { Request }
      import Http'Response { Response }
      import Http'Server
      import Os'Process

      main = \(ctx context) none {
        x = "hello"

        if _ = Server'Serve(
          ctx.Http,
          "127.0.0.1:8081",
          \(r Request) Response {
            Response{Status: 200, Headers: {string: string}, Body: x}
          },
        ) as none {
          none
        } else {
          Process'Exit(ctx.Os, 1)
        }
      }
      """
    When I successfully run `pen build`
    And I run the following script:
      """sh
      set -e

      ./app &
      trap 'kill $!' EXIT

      [ "$(curl --fail --retry 10 --retry-all-errors --retry-delay 1 --silent http://127.0.0.1:8081)" = hello ]

      curl \
        --fail \
        --fail-early \
        --header 'Connection: close' \
        --max-time 30 \
        --output /dev/null \
        --parallel \
        --parallel-max 64 \
        --silent \
        'http://127.0.0.1:8081?[1-50000]'
      """
    Then the exit status should be 0

  Scenario: Finish a handler after its client disconnects
    Given a file named "main.pen" with:
      """pen
      import Http'Request { Request }
      import Http'Response { Response }
      import Http'Server
      import Os'Process
      import Os'Time

      main = \(ctx context) none {
        xs = [string
          (\() string {
            _ = Time'Sleep(ctx.Os, 3000)

            "hello"
          })(),
        ]

        if _ = Server'Serve(
          ctx.Http,
          "127.0.0.1:8082",
          \(r Request) Response {
            Response{
              Status: 200,
              Headers: {string: string},
              Body: if r.Uri == "/slow" { first(xs) } else { "" },
            }
          },
        ) as none {
          none
        } else {
          Process'Exit(ctx.Os, 1)
        }
      }

      first = \(xs [string]) string {
        if [x, ..._] = xs {
          x()
        } else {
          ""
        }
      }
      """
    When I successfully run `pen build`
    And I run the following script:
      """sh
      set -e

      ./app &
      trap 'kill $!' EXIT

      curl --fail --retry 10 --retry-all-errors --retry-delay 1 --silent http://127.0.0.1:8082

      if curl --max-time 1 --silent http://127.0.0.1:8082/slow; then
        exit 1
      fi

      [ "$(curl --fail --max-time 10 --silent http://127.0.0.1:8082/slow)" = hello ]
      """
    Then the exit status should be 0
