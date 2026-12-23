-- A diagnostic goes to the file its range lies in, whichever file's unit
-- raised it: the body of pk.vhd in pkb.vhd lacks the body of procedure p,
-- which is reported at the declaration in pk.vhd, before the diagnostic
-- of pk.vhd's own unit below it, as `downto eval` prints them. An edit of
-- pkb.vhd that adds the body clears it on pk.vhd, which was not edited.
-- RUN: downto serve session pk.vhd pkb.vhd | FileCheck %s
-- CHECK: reply "init"
-- CHECK-NEXT: publish pk.vhd
-- CHECK-NEXT: 1:12-1:13 error DT0220 procedure p has no body
-- CHECK-NEXT: 2:26-2:28 error DT0400 value -1 is outside the range
-- CHECK-NEXT: publish pkb.vhd v1 none
-- CHECK-NEXT: reply 1 null
-- CHECK-NEXT: publish pk.vhd
-- CHECK-NEXT: 2:26-2:28 error DT0400 value -1 is outside the range
-- CHECK-NEXT: publish pkb.vhd v2 none
-- CHECK-NEXT: status 1
-- CHECK-NEXT: batch agrees
-- FILE: session
initialize
open pkb.vhd
request 1 textDocument/definition {"textDocument":{"uri":"file:///work/pkb.vhd"},"position":{"line":0,"character":0}}
edit pkb.vhd 0:18 0:18 "\n  procedure p is begin end;"
-- FILE: pk.vhd
package pk is
  procedure p;
  constant k : natural := -1;
end package;
-- FILE: pkb.vhd
package body pk is
end package body;
