-- An elaboration that takes no more work than the limit is as without one.
-- RUN: downto elab --max-work 80 --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   x: work.leaf(a)
-- CHECK-NEXT:     generic n : natural = 2
-- CHECK-NEXT:     constant c : natural = 3
-- CHECK-NOT: DT0471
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
end architecture;
