-- The range of a loop has values where the subtype of an array gives them,
-- also of an element whose index is not static, and expressions elsewhere
-- (DS-9, LRM 10.10, 16.2).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process p in block 0: process on m, n, m(0) at
-- CHECK-NEXT: variable held : type 5 at
-- CHECK-NEXT: for k : type 6 in 3 downto 0 loop at
-- CHECK-NEXT: q <= m(0)(k)
-- CHECK-NEXT: for k : type 6 in 1 downto 0 loop at
-- CHECK-NEXT: q <= m(k)(0)
-- CHECK-NEXT: for k : type 6 in 1 to 5 loop at
-- CHECK-NEXT: q <= held(k)
-- CHECK-NEXT: for k : type 6 in n downto 1 loop at
-- CHECK-NEXT: q <= held(k)
-- CHECK-NEXT: for k : type 6 in 0 to n loop at
-- CHECK-NEXT: q <= held(k)
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  type rows is array (0 to 1) of bit_vector(3 downto 0);
  signal m : rows;
  signal n : natural;
  signal q : bit;
begin
  p : process (all)
    variable held : bit_vector(1 to 5);
  begin
    for k in m(n)'range loop
      q <= m(0)(k);
    end loop;
    for k in rows'reverse_range loop
      q <= m(k)(0);
    end loop;
    for k in held'range loop
      q <= held(k);
    end loop;
    for k in n downto held'left loop
      q <= held(k);
    end loop;
    for k in natural range 0 to n loop
      q <= held(k);
    end loop;
  end process;
end architecture;
