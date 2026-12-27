-- A subtype that 'SUBTYPE or 'ELEMENT denotes is that of the object in the call
-- under way (LRM 5.3.2.2, 16.2.2, 16.2.3): 100 times the length, and ten times
-- the left and once the right bound of an element. A value whose length is
-- another than that of such a subtype is an error (LRM 9.3.6).
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.top entity t.vhd
-- CHECK-NEXT: work.top(rtl) architecture t.vhd
-- CHECK-NEXT: type work.top(rtl).words = array (<>)
-- CHECK-NEXT: constant work.top(rtl).narrow = 202
-- CHECK-NEXT: constant work.top(rtl).wide = 303
-- CHECK-NEXT: constant work.top(rtl).right_length = "0101" (3 downto 0)
-- CHECK-NEXT: constant work.top(rtl).wrong_length : error
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: error[DT0401]: value of length 3 does not match the length 4 of bit_vector
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  type words is array (natural range <>) of bit_vector;
  function sizes(x : words) return natural is
    variable whole : x'subtype;
    variable part : x'element;
    variable one : x(x'low)'subtype;
  begin
    return 100 * whole'length + 10 * part'left + one'right;
  end function;
  signal s : bit_vector(3 downto 0);
  constant narrow : natural := sizes((1 to 2 => "101"));
  constant wide : natural := sizes((1 to 3 => bit_vector'("0110")));
  constant right_length : s'subtype := "0101";
  constant wrong_length : s'subtype := "010";
begin
end architecture;
