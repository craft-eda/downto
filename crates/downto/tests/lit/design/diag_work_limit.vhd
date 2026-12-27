-- The design of a hierarchy beyond the limit on the work of its elaboration is
-- empty, with the error of the limit.
-- RUN: not downto design --max-work 80 --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: unit
-- CHECK: t.vhd:315..318: error[DT0471]: nothing of the hierarchy is elaborated: the elaboration takes more than the limit of 80 units of work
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
