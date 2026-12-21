-- An assignment target in the form of an aggregate takes the type of the
-- value assigned (LRM 10.5.2.1, 10.6.2.1). Both reference tools accept it.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 69..75 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 69..70 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 74..75 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 102..108 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 102..103 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 107..108 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 119..127 (hi, lo) : std.standard.bit_vector
-- CHECK-NEXT: 120..122 hi : std.standard.bit_vector
-- CHECK-NEXT: 124..126 lo : std.standard.bit_vector
-- CHECK-NEXT: 131..132 w : std.standard.bit_vector
-- CHECK-NEXT: 197..203 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 197..198 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 202..203 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 218..224 (x, y) : std.standard.bit_vector
-- CHECK-NEXT: 219..220 x : std.standard.bit
-- CHECK-NEXT: 222..223 y : std.standard.bit
-- CHECK-NEXT: 228..229 v : std.standard.bit_vector
-- CHECK-NEXT: 235..251 (0 => x, 1 => y) : std.standard.bit_vector
-- CHECK-NEXT: 236..237 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 241..242 x : std.standard.bit
-- CHECK-NEXT: 244..245 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 249..250 y : std.standard.bit
-- CHECK-NEXT: 255..256 v : std.standard.bit_vector
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  signal hi, lo : bit_vector(0 to 1);
  signal w : bit_vector(0 to 3);
begin
  (hi, lo) <= w;
  process
    variable x, y : bit;
    variable v : bit_vector(0 to 1);
  begin
    (x, y) := v;
    (0 => x, 1 => y) := v;
    wait;
  end process;
end;
