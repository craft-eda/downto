-- An element of a record element of a function result is a value and no
-- variable or signal, so it cannot be a target or the actual of a
-- variable or signal parameter (LRM 4.2.2.1, 8.1, 10.6.2.1).
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:439..453: error[DT0335]: the target of a variable assignment must be a name of a variable (LRM 10.6.2.1)
-- CHECK-NEXT: t.vhd:460..466: error[DT0341]: the actual for variable parameter v must be a name of a variable (LRM 4.2.2.1)
-- CHECK-NEXT: t.vhd:475..481: error[DT0341]: the actual for signal parameter v must be a name of a signal (LRM 4.2.2.1)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type pair is record
    a : bit_vector(1 to 2);
  end record;
  function f return pair;
  procedure q(variable v : inout bit);
  procedure r(signal v : in bit);
end package;
package body p is
  function f return pair is
  begin
    return (a => "01");
  end function;
  procedure q(variable v : inout bit) is
  begin
  end procedure;
  procedure r(signal v : in bit) is
  begin
  end procedure;
  procedure t is
  begin
    f.a(1) := '1';
    q(f.a(1));
    r(f.a(1));
  end procedure;
end package body;
