-- The limit on the work of an elaboration: the first instance that would pass
-- it is DT0471 at its statement, once, and neither it nor an instance after
-- it is elaborated. The instances before it are complete.
-- RUN: not downto elab --max-work 80 --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   x: work.leaf(a)
-- CHECK-NEXT:     generic n : natural = 2
-- CHECK-NEXT:     constant c : natural = 3
-- CHECK-NEXT:   y: not elaborated
-- CHECK-NEXT:   z: not elaborated
-- CHECK-NEXT: t.vhd:423..432: error[DT0471]: neither this instance nor any after it is elaborated: the elaboration takes more than the limit of 80 units of work (in instance :top:y)
-- CHECK-NOT: {{[a-z]}}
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
