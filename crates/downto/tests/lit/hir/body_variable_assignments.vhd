-- Variable assignments to names, slices and aggregates.
-- RUN: downto hir --bodies --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 0 signal s : (subtype bit)
-- CHECK-NEXT: 1 signal t : (subtype bit)
-- CHECK-NEXT: 2 signal v : (subtype bit_vector (index (downto 3 0)))
-- CHECK-NEXT: process
-- CHECK-NEXT: body concurrent
-- CHECK-NEXT: process
-- CHECK-NEXT: body process
-- CHECK-NEXT: 0 variable x : (subtype integer)
-- CHECK-NEXT: 1 variable y : (subtype integer)
-- CHECK-NEXT: 2 variable w : (subtype bit_vector (index (downto 3 0)))
-- CHECK-NEXT: variable-assign x := 1
-- CHECK-NEXT: variable-assign (apply w (downto 1 0)) := "10"
-- CHECK-NEXT: variable-assign (aggregate x y) := (aggregate y x)
-- CHECK-NEXT: wait
-- CHECK-NOT: {{[a-z]}}
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  signal s, t : bit;
  signal v : bit_vector(3 downto 0);
begin
  process
    variable x, y : integer;
    variable w : bit_vector(3 downto 0);
  begin
    x := 1;
    w(1 downto 0) := "10";
    (x, y) := (y, x);
    wait;
  end process;
end architecture;
