-- A name keeps its index expressions and bounds where the design gives them
-- only when it runs, and has their values where elaboration knows them. An
-- alias is the object it names, converted to the index range of the alias
-- where that is another, and a signal of a package is an object outside the
-- unit (DS-5, DS-9, LRM 6.6.2, 8.4, 8.5).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 3 downto 0) of type 1
-- CHECK-NEXT: type 3: std.standard.integer range 0 to 3
-- CHECK-NEXT: type 4: std.standard.bit_vector array (type 0 range 1 downto 0) of type 1
-- CHECK-NEXT: type 5: pair = work.pack.pair record (first : type 1; second : type 4)
-- CHECK-NEXT: type 6: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 7: std.standard.bit_vector array (type 0 range <>) of type 1
-- CHECK-NEXT: type 8: std.standard.bit_vector array (type 0 range 2 downto 1) of type 1
-- CHECK-NEXT: type 9: std.standard.bit_vector array (type 0 range 0 to 3) of type 1
-- CHECK-NEXT: type 10: std.standard.bit_vector array (type 0 range 3 downto 2) of type 1
-- CHECK-NEXT: type 11: std.standard.integer range 0 to 1
-- CHECK-NEXT: type 12: table = work.pack.table array (type 11 range 0 to 1) of type 2
-- CHECK-NEXT: port v : in type 2, unresolved at
-- CHECK-NEXT: port i : in type 3, unresolved at
-- CHECK-NEXT: port p : in type 5, unresolved at
-- CHECK-NEXT: signal q1 : type 1, unresolved at
-- CHECK-NEXT: signal q2 : type 1, unresolved at
-- CHECK-NEXT: signal q3 : type 1, unresolved at
-- CHECK-NEXT: signal q4 : type 1, unresolved at
-- CHECK-NEXT: signal q5 : type 1, unresolved at
-- CHECK-NEXT: signal q6 : type 1, unresolved at
-- CHECK-NEXT: signal q7 : type 1, unresolved at
-- CHECK-NEXT: signal w1 : type 4, unresolved at
-- CHECK-NEXT: signal w2 : type 4, unresolved at
-- CHECK-NEXT: global 0 work.pack.rom : type 12 = ("0011" (3 downto 0), "0101" (3 downto 0)) (0 to 1) at
-- CHECK-NEXT: global 1 work.pack.shared_bit : type 1, unresolved at
-- CHECK-NEXT: process in block 0: assignment on v, i at
-- CHECK-NEXT: q1 <= v(i)
-- CHECK-NEXT: process in block 0: assignment on v(2) at
-- CHECK-NEXT: q2 <= v(2)
-- CHECK-NEXT: process in block 0: assignment on v, i at
-- CHECK-NEXT: w1 <= v(i downto (i - 1)) as type 4
-- CHECK-NEXT: process in block 0: assignment on v(2 downto 1) at
-- CHECK-NEXT: w2 <= v(2 downto 1) as type 4
-- CHECK-NEXT: process in block 0: assignment on p.second, i at
-- CHECK-NEXT: q3 <= p.second(i)
-- CHECK-NEXT: process in block 0: assignment on v as type 9, i at
-- CHECK-NEXT: q4 <= v as type 9(i)
-- CHECK-NEXT: process in block 0: assignment on v(3 downto 2)(3) at
-- CHECK-NEXT: q5 <= v(3 downto 2)(3)
-- CHECK-NEXT: process in block 0: assignment on i at
-- CHECK-NEXT: q6 <= global 0(i)(2)
-- CHECK-NEXT: process in block 0: assignment on global 1 at
-- CHECK-NEXT: q7 <= global 1
-- FILE: t.vhd
package pack is
  type pair is record
    first  : bit;
    second : bit_vector(1 downto 0);
  end record;
  type table is array (0 to 1) of bit_vector(3 downto 0);
  constant rom : table := ("0011", "0101");
  signal shared_bit : bit;
end package;
use work.pack.all;
entity top is
  port (v : in bit_vector(3 downto 0); i : in natural range 0 to 3; p : in pair);
end entity;
architecture rtl of top is
  alias reversed : bit_vector(0 to 3) is v;
  alias upper is v(3 downto 2);
  signal q1, q2, q3, q4, q5, q6, q7 : bit;
  signal w1, w2 : bit_vector(1 downto 0);
begin
  q1 <= v(i);
  q2 <= v(1 + 1);
  w1 <= v(i downto i - 1);
  w2 <= v(2 downto 1);
  q3 <= p.second(i);
  q4 <= reversed(i);
  q5 <= upper(3);
  q6 <= rom(i)(2);
  q7 <= shared_bit;
end architecture;
