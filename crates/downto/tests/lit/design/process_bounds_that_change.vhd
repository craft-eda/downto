-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 7 downto 0) of type 1
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 0 range <>) of type 1
-- CHECK-NEXT: type 4: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 5: std.standard.bit_vector array (type 0 range own'left downto 0) of type 1
-- CHECK-NEXT: type 6: std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 7: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: unknown 0: the subtype of variable w: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the subtype of variable w is not evaluated (object) (in work.top(rtl))
-- CHECK-NEXT: unknown 1: a part of the value assigned: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: a part of the value assigned is not evaluated (failed) (in work.top(rtl))
-- CHECK-NEXT: unknown 2: the subtype of variable x: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the subtype of variable x is not evaluated (object) (in work.top(rtl))
-- CHECK-NEXT: port v : in type 2, unresolved at
-- CHECK-NEXT: port o : out type 1, unresolved at
-- CHECK-NEXT: process in block 0: process on list v at
-- CHECK-NEXT: variable n : type 0 = 8 at
-- CHECK-NEXT: variable w : unknown 0 at
-- CHECK-NEXT: call subprogram 0()
-- CHECK-NEXT: w := (others => unknown 1) : type 3
-- CHECK-NEXT: n := subprogram 1() : type 0
-- CHECK-NEXT: o <= unknown 0
-- CHECK-NEXT: subprogram 0: procedure work.top(rtl).<unlabelled 0>.p[] in process 0 at
-- CHECK-NEXT: bound own'left : type 4 = (n - 1) at
-- CHECK-NEXT: variable own : type 5 at
-- CHECK-NEXT: n := 4
-- CHECK-NEXT: own := (others => '0') : type 3
-- CHECK-NEXT: subprogram 1: function work.top(rtl).<unlabelled 0>.outer[return std.standard.integer] return type 0 in process 0 at
-- CHECK-NEXT: variable x : unknown 2 at
-- CHECK-NEXT: return value x'length : type 4
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0600]: the subtype of variable w is not evaluated (object) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the subtype of variable x is not evaluated (object) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: a part of the value assigned is not evaluated (failed) (in work.top(rtl))

-- FILE: t.vhd
entity top is
  port (v : in bit_vector(7 downto 0); o : out bit);
end entity;
architecture rtl of top is
begin
  process (v)
    variable n : natural := 8;
    alias a : bit_vector(n - 1 downto 0) is v;
    subtype s is bit_vector(n - 1 downto 0);
    variable w : s;
    procedure p is
      variable own : bit_vector(n - 1 downto 0);
    begin
      n := 4;
      own := (others => '0');
    end procedure;
    function outer return natural is
      variable x : s;
    begin
      return x'length;
    end function;
  begin
    p;
    w := (others => a(0));
    n := outer;
    o <= w(0);
  end process;
end architecture;
