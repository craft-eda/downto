-- Units with identical text lower identically wherever they appear: the digest
-- covers item tree, declaration expressions and bodies, and only diagnostics
-- carry positions.
-- RUN: not downto hir --digest a=a.vhd b=b.vhd 2>&1 | FileCheck %s
-- CHECK: a.p package a.vhd
-- CHECK-NEXT: digest [[P:[0-9a-f]+]]
-- CHECK: a.p package body a.vhd
-- CHECK-NEXT: digest [[B:[0-9a-f]+]]
-- CHECK: b.p package b.vhd
-- CHECK-NEXT: digest [[P]]
-- CHECK: b.p package body b.vhd
-- CHECK-NEXT: digest [[B]]
-- CHECK: a.vhd:40..46: error[DT0112]: 'others' must be the only choice of the last element association
-- CHECK-NEXT: b.vhd:51..57: error[DT0112]: 'others' must be the only choice of the last element association
-- CHECK-NOT: {{[a-z]}}
-- FILE: a.vhd
package p is
  constant c : integer := (others => 0, 1 => 2);
  function f return integer;
end;
package body p is
  function f return integer is
    variable v : integer := 1;
  begin
    return v + 1;
  end;
end;
-- FILE: b.vhd


-- moved
package p is
  constant c : integer := (others => 0, 1 => 2);
  function f return integer;
end;
package body p is
  function f return integer is
    variable v : integer := 1;

  -- more
  begin
    return v + 1;
  end;
end;
