-- A process of a generate statement is elaborated for each block: a range, a
-- constant and an initial value of its declarative part can depend on the
-- generate parameter, as can the values in its statements (DS-7, DS-8, LRM
-- 11.9, 14.5.3).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process p in block 1: process on list clk at
-- CHECK-NEXT: constant last : type 1 = 1 at
-- CHECK-NEXT: variable r : type 3 at
-- CHECK-NEXT: variable k : type 5 = 0 at
-- CHECK-NEXT: r(1) := q(0)
-- CHECK-NEXT: for j : type 6 in 1 downto 0 loop at
-- CHECK-NEXT: q(0) <= r(j)
-- CHECK-NEXT: if (k = 0) : type 7
-- CHECK-NEXT: k := 1
-- CHECK-NEXT: process p in block 2: process on list clk at
-- CHECK-NEXT: constant last : type 1 = 4 at
-- CHECK-NEXT: variable r : type 8 at
-- CHECK-NEXT: variable k : type 9 = 1 at
-- CHECK-NEXT: r(4) := q(1)
-- CHECK-NEXT: for j : type 6 in 4 downto 0 loop at
-- CHECK-NEXT: q(1) <= r(j)
-- CHECK-NEXT: if (k = 1) : type 7
-- CHECK-NEXT: k := 3
-- FILE: t.vhd
entity top is
  port (clk : in bit);
end entity;
architecture rtl of top is
  type numbers is array (natural range <>) of natural;
  constant widths : numbers := (2, 5);
  signal q : bit_vector(1 downto 0);
begin
  g : for i in widths'range generate
    constant width : natural := widths(i);
  begin
    p : process (clk)
      constant last : natural := width - 1;
      variable r : bit_vector(last downto 0);
      variable k : natural range 0 to last := i;
    begin
      r(last) := q(i);
      for j in r'range loop
        q(i) <= r(j);
      end loop;
      if k = i then
        k := last - i;
      end if;
    end process;
  end generate;
end architecture;
