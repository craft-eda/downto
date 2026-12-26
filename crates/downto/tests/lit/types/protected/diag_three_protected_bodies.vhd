-- Each body of a protected type after the first is reported (LRM 5.6.1).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:131..132: error[DT0208]: protected type t already has a body (LRM 5.6.1)
-- CHECK-NEXT: t.vhd:82..83: note: first body here
-- CHECK-NEXT: t.vhd:180..181: error[DT0208]: protected type t already has a body (LRM 5.6.1)
-- CHECK-NEXT: t.vhd:82..83: note: first body here
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type t is protected
  end protected;
end;
package body p is
  type t is protected body
  end protected body;
  type t is protected body
  end protected body;
  type t is protected body
  end protected body;
end;
