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

      type foo {
        body string
      }

      main = \(ctx context) none {
        x = foo{body: "hello"}

        e = Server'Serve(
          ctx.Http,
          "127.0.0.1:8081",
          \(r Request) Response {
            Response{Status: 200, Headers: {string: string}, Body: x.body}
          },
        )

        if e = e as none {
          none
        } else {
          Process'Exit(ctx.Os, 1)
        }
      }
      """
    When I successfully run `pen build`
    And I run `./app` in the background
    And I successfully run `curl --fail --retry 10 --retry-connrefused http://127.0.0.1:8081`
    Then I successfully run `curl --fail --fail-early --max-time 30 --parallel --parallel-max 64 --silent --header 'Connection: close' --output /dev/null http://127.0.0.1:8081?[1-50000]`
