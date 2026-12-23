-- exit without shutdown ends the session with status 1, and so does the
-- end of the input without exit.
-- RUN: downto serve session | FileCheck %s
-- CHECK: reply "init"
-- CHECK-NEXT: status 1
-- CHECK-NEXT: batch agrees
-- CHECK-NOT: reply
-- FILE: session
initialize
send {"method":"exit"}
request 1 shutdown
