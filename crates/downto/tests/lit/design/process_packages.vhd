-- A package declared in a process or in a package of it has its objects
-- among those of the process, with its name (DS-5, LRM 4.7, 11.3). So has an
-- instance of a package.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: process p in block 0: process on list clk at
-- CHECK-NEXT: constant first of work.top(rtl).p.own : type 1 = 2 at
-- CHECK-NEXT: variable count of work.top(rtl).p.own : type 1 = 3 at
-- CHECK-NEXT: variable count of work.top(rtl).p.own.deep : type 0 at
-- CHECK-NEXT: constant size of work.top(rtl).p.mine : type 1 = 8 at
-- CHECK-NEXT: constant last of work.top(rtl).p.mine : type 1 = 7 at
-- CHECK-NEXT: variable x : type 3 at
-- CHECK-NEXT: variable n : type 1 = 7 at
-- CHECK-NEXT: count := (count + 2) : type 4
-- CHECK-NEXT: count := x(2)
-- CHECK-NEXT: n := 7
-- FILE: t.vhd
package slots is
  generic (size : natural);
  constant last : natural := size - 1;
end package;
entity top is
  port (clk : in bit);
end entity;
architecture rtl of top is
begin
  p : process (clk)
    package own is
      constant first : natural := 2;
      variable count : natural := first + 1;
      type pair is array (0 to first) of bit;
      package deep is
        variable count : bit;
      end package;
    end package;
    package mine is new work.slots generic map (size => 8);
    variable x : own.pair;
    variable n : natural := mine.last;
  begin
    own.count := own.count + own.first;
    own.deep.count := x(own.first);
    n := mine.last;
  end process;
end architecture;
