-- Choice errors in array aggregates, which the evaluator reports once the
-- context gives the index range (LRM 9.3.3.1, 9.3.3.3; decision 0020):
-- more positional elements than the context range holds alongside `others`
-- (`too_many`) and a choice outside that range alongside `others`
-- (`outside`, `low`) are DT0415; an index given by two choices (`twice`)
-- or by none (`gap`) is DT0414; a range choice whose direction differs from
-- the context range (`against`), or from a range choice whose value has the
-- type of the aggregate (`mixed`), is DT0416. A record element given twice
-- is reported by typing (DT0319) and prints no value. The ok_ constants are
-- the clean twins. NVC 1.23.1 and GHDL 6.1.0 reject too_many, outside, low,
-- twice, gap and field_twice at analysis. GHDL reports `against` and then
-- stops with an internal error; NVC accepts it. Both accept `mixed`, which
-- the text of 9.3.3.3 makes an error.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT:   constant work.p.field_twice : error
-- CHECK-NEXT:   constant work.p.ok_field = (a => 1, b => 3)
-- CHECK-NEXT: work.s package t.vhd
-- CHECK-NEXT:   type work.s.iv = array (<>)
-- CHECK-NEXT:   constant work.s.too_many : error
-- CHECK-NEXT:   constant work.s.ok_many = "101" (0 to 2)
-- CHECK-NEXT:   constant work.s.outside : error
-- CHECK-NEXT:   constant work.s.ok_outside = "001111" (0 to 5)
-- CHECK-NEXT:   constant work.s.low : error
-- CHECK-NEXT:   constant work.s.ok_low = "11100" (-1 to 3)
-- CHECK-NEXT:   constant work.s.twice : error
-- CHECK-NEXT:   constant work.s.ok_twice = "11" (0 to 1)
-- CHECK-NEXT:   constant work.s.gap : error
-- CHECK-NEXT:   constant work.s.ok_gap = "110" (0 to 2)
-- CHECK-NEXT:   constant work.s.against : error
-- CHECK-NEXT:   constant work.s.ok_against = "1010" (3 downto 0)
-- CHECK-NEXT:   constant work.s.mixed : error
-- CHECK-NEXT:   constant work.s.ok_mixed = "1011" (0 to 3)
-- CHECK-NEXT: t.vhd:114..117: error[DT0415]: the aggregate has 3 positional elements, but the index range 0 to 1 that the context gives it holds 2
-- CHECK-NEXT: t.vhd:254..260: error[DT0415]: choice 5 is outside the index range 0 to 3 that the context gives the aggregate
-- CHECK-NEXT: t.vhd:395..402: error[DT0415]: choice -1 is outside the index range 0 to 3 that the context gives the aggregate
-- CHECK-NEXT: t.vhd:547..548: error[DT0414]: index 0 is given by more than one choice
-- CHECK-NEXT: t.vhd:665..685: error[DT0414]: index 1 is given by no choice
-- CHECK-NEXT: t.vhd:801..807: error[DT0416]: range choice 0 to 3 runs to, but the index range that the context gives the aggregate runs downto
-- CHECK-NEXT: t.vhd:983..993: error[DT0416]: range choice 3 downto 2 runs downto, but a range choice whose value has the type of the aggregate runs to
-- CHECK-NEXT: t.vhd:1203..1204: error[DT0319]: element a of record type r is given more than once
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package s is
  type iv is array (integer range <>) of bit;
  constant too_many : bit_vector(0 to 1) := ('1', '0', '1', others => '0');
  constant ok_many : bit_vector(0 to 2) := ('1', '0', '1', others => '0');
  constant outside : bit_vector(0 to 3) := (2 to 5 => '1', others => '0');
  constant ok_outside : bit_vector(0 to 5) := (2 to 5 => '1', others => '0');
  constant low : iv(0 to 3) := (-1 to 1 => '1', others => '0');
  constant ok_low : iv(-1 to 3) := (-1 to 1 => '1', others => '0');
  constant twice : bit_vector(0 to 1) := (0 => '1', 0 => '0', 1 => '1');
  constant ok_twice : bit_vector(0 to 1) := (0 => '1', 1 => '1');
  constant gap : bit_vector := (0 => '1', 2 => '0');
  constant ok_gap : bit_vector := (0 => '1', 1 => '1', 2 => '0');
  constant against : bit_vector(3 downto 0) := (0 to 3 => bit_vector'("1010"));
  constant ok_against : bit_vector(3 downto 0) := (3 downto 0 => bit_vector'("1010"));
  constant mixed : bit_vector := (0 to 1 => bit_vector'("10"), 3 downto 2 => '1');
  constant ok_mixed : bit_vector := (0 to 1 => bit_vector'("10"), 2 to 3 => '1');
end package;
package p is
  type r is record
    a, b : integer;
  end record;
  constant field_twice : r := (a => 1, a => 2, b => 3);
  constant ok_field : r := (a => 1, b => 3);
end package;
