-- A default that is not static is evaluated when a call leaves its
-- formal without an actual, so a failure inside it is reported at the
-- call, with a note where evaluation stopped, beside the DT0902 warning
-- at the default.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT:   constant work.p(body).k3 : error
-- CHECK-NEXT: t.vhd:81..85: warning[DT0902]: the default expression of an interface object is not static, as seed is an impure function: it must be static (LRM 6.5.2, 9.4)
-- CHECK-NEXT: t.vhd:293..294: error[DT0402]: division by zero, in the call of h
-- CHECK-NEXT: t.vhd:180..185: note: evaluation stopped here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  impure function seed return integer;
  function h (n : integer := seed) return integer;
end;
package body p is
  impure function seed return integer is begin return 1 / 0; end;
  function h (n : integer := seed) return integer is begin return n; end;
  constant k3 : integer := h;
end;
