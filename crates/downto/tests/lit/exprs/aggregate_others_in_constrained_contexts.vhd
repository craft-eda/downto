-- An aggregate with others in a context with a constrained array subtype:
-- a generic, a port default, a constant, a signal and a qualified
-- expression (LRM 9.3.3.3 b, c, f, g, i). Without others an unconstrained
-- constant takes the bounds of its value. Both reference tools accept it.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: 38..44 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 38..39 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 43..44 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 49..64 (others => '1') : std.standard.bit_vector
-- CHECK-NEXT: 60..63 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT: 93..99 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 93..94 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 98..99 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 104..119 (others => '0') : std.standard.bit_vector
-- CHECK-NEXT: 115..118 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 179..189 7 downto 0 : std.standard.integer range
-- CHECK-NEXT: 179..180 7 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 188..189 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 215..230 (others => '0') : std.standard.bit_vector
-- CHECK-NEXT: 226..229 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: 256..262 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 256..257 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 261..262 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 267..282 (others => '1') : std.standard.bit_vector
-- CHECK-NEXT: 278..281 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT: 313..333 byte'(others => '1') : std.standard.bit_vector qualified
-- CHECK-NEXT: 318..333 (others => '1') : std.standard.bit_vector
-- CHECK-NEXT: 329..332 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT: 364..374 ('0', '1') : std.standard.bit_vector
-- CHECK-NEXT: 365..368 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: 370..373 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  generic (g : bit_vector(0 to 1) := (others => '1'));
  port (p : in bit_vector(0 to 1) := (others => '0'));
end;
architecture a of e is
  subtype byte is bit_vector(7 downto 0);
  constant c : byte := (others => '0');
  signal s : bit_vector(0 to 3) := (others => '1');
  constant q : bit_vector := byte'(others => '1');
  constant u : bit_vector := ('0', '1');
begin
end;
