-- An instance beyond the limit on the work of an elaboration has an unknown
-- binding that cites the error, and the instances before it are complete.
-- RUN: not downto design --max-work 80 --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.leaf(a)
-- CHECK: constant c : type 0 = 3
-- CHECK: unit 1: work.top(a)
-- CHECK: unknown 0: what instance y is bound to: error, DT0471 at t.vhd:423..432: neither this instance nor any after it is elaborated
-- CHECK-NEXT: unknown 1: what instance z is bound to: error, DT0471 at t.vhd:423..432: neither this instance nor any after it is elaborated
-- CHECK-NEXT: instance x in block 0: unit 0
-- CHECK-NEXT: instance y in block 0: unknown 0
-- CHECK-NEXT: instance z in block 0: unknown 1
-- CHECK: error[DT0471]
-- CHECK-NOT: error
-- FILE: t.vhd
entity leaf is
  generic (n : natural);
end entity;
architecture a of leaf is
  function sum(n : natural) return natural is
    variable r : natural := 0;
  begin
    for i in 1 to n loop
      r := r + i;
    end loop;
    return r;
  end function;
  constant c : natural := sum(n);
begin
end architecture;
entity top is
end entity;
architecture a of top is
begin
  x : entity work.leaf generic map (n => 2);
  y : entity work.leaf generic map (n => 1000000);
  z : entity work.leaf generic map (n => 2);
end architecture;
