-- Each list of statements keeps its order, also that of the last branch of an
-- if statement and of an alternative (DS-9, LRM 10.8, 10.9).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process p in block 0: process on list a, n at
-- CHECK-NEXT: variable k : type 0 at
-- CHECK-NEXT: if (n = 1) : type 3
-- CHECK-NEXT: q <= a
-- CHECK-NEXT: k := 1
-- CHECK-NEXT: else
-- CHECK-NEXT: k := 2
-- CHECK-NEXT: q <= '0'
-- CHECK-NEXT: k := (k + 1) : type 2
-- CHECK-NEXT: case n
-- CHECK-NEXT: when 1
-- CHECK-NEXT: k := 3
-- CHECK-NEXT: q <= '1'
-- CHECK-NEXT: when others
-- CHECK-NEXT: q <= a
-- CHECK-NEXT: k := 4
-- CHECK-NEXT: null
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  signal n : integer;
  signal a, q : bit;
begin
  p : process (a, n)
    variable k : integer;
  begin
    if n = 1 then
      q <= a;
      k := 1;
    else
      k := 2;
      q <= '0';
      k := k + 1;
    end if;
    case n is
      when 1 =>
        k := 3;
        q <= '1';
      when others =>
        q <= a;
        k := 4;
        null;
    end case;
  end process;
end architecture;
