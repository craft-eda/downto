-- The actual n - 3 = 0 of a package instance declared in a subprogram is
-- outside positive: the error is at the call that elaborates the instance (LRM
-- 14.6, 6.5.6.2), and the constant e has no value.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   generic n : natural = 3
-- CHECK-NEXT:   constant e : ?
-- CHECK-NEXT: t.vhd:334..338: error[DT0400]: value 0 is outside the range 1 to 2147483647 of positive, in the call of f (in instance :top)
-- CHECK-NEXT: t.vhd:256..261: note: evaluation stopped here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g is
  generic (w : positive);
  constant k : natural := w * 2;
end package;
entity top is
  generic (n : natural := 3);
end entity;
architecture a of top is
  function f(x : natural) return natural is
    package q is new work.g generic map (w => n - 3);
  begin
    return q.k + x;
  end function;
  constant e : natural := f(1);
begin
end architecture;
