-- The generics after a misplaced generic map are still those of the clause of
-- a block, a component or a subprogram, and a library package stays
-- uninstantiated (LRM 4.2.1, 4.7, 6.5.6.1).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   constant kl : ?
-- CHECK-NEXT:   constant kf : ?
-- CHECK-NEXT:   b: block
-- CHECK-NEXT:     generic m : integer = 1
-- CHECK-NEXT:     generic o : integer = 2
-- CHECK-NEXT:     constant kb : integer = 2
-- CHECK-NEXT:   u: unbound [component k]
-- CHECK-NEXT: t.vhd:149..149: error[DT0101]: expected ')'
-- CHECK-NEXT: t.vhd:386..386: error[DT0101]: expected ')'
-- CHECK-NEXT: t.vhd:586..586: error[DT0101]: expected ';' or ')'
-- CHECK-NEXT: t.vhd:705..706: error[DT0215]: c is declared in an uninstantiated package, which makes nothing visible outside itself (LRM 4.7)
-- CHECK-NEXT: t.vhd:735..736: error[DT0353]: f is an uninstantiated subprogram: only an instance of it may be called (LRM 4.2.1)
-- CHECK-NEXT: t.vhd:791..791: error[DT0101]: expected ';' or ')'
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g is
  generic (n : integer);
  constant c : integer := n;
end package;
package l is
  generic (
    package r1 is new work.g generic map (<>generic map (<>);
    package r2 is new work.g generic map (<>));
  constant c : integer := r2.c;
end package;
entity top is
end entity;
architecture rtl of top is
  function f
    generic (
      package r1 is new work.g generic map (<>generic map (<>);
      package r2 is new work.g generic map (<>))
    parameter (x : integer) return integer is
  begin
    return r2.c;
  end function;
  component k is
    generic (m : integer := 1 generic map (<>); o : integer := 2);
    port (x : in bit := '0');
  end component;
  constant kl : integer := work.l.c;
  constant kf : integer := f(1);
begin
  b : block is
    generic (m : integer := 1 generic map (<>); o : integer := 2);
    constant kb : integer := o;
  begin
  end block;
  u : component k;
end architecture;
