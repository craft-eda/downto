-- TO_STRING gives the string representation of a scalar (LRM 5.2.6, 5.7):
-- an integer in decimal, an enumeration literal in lowercase, a TIME in
-- the unit of the resolution limit or in UNIT, a REAL in standard form
-- with a sign in the exponent, or in fixed form with DIGITS digits. Of a
-- one-dimensional array whose element type is a character type it gives
-- the elements' character literals (5.3.2.4). TO_BSTRING, TO_OSTRING and
-- TO_HSTRING and their aliases give binary, octal and hexadecimal digits,
-- padded on the left with zeros, in upper case (5.3.2.4). TO_STRING with a
-- FORMAT is not evaluated. NVC 1.23.1 and GHDL 6.1.0 give the same values,
-- except that NVC writes the reals as -1234.5 and 1e-07, GHDL writes
-- -1.2345e3 without the exponent's sign and lacks the aliases TO_BSTRING,
-- TO_HEX_STRING and TO_OCTAL_STRING, and both evaluate the FORMAT form.
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: work.l package t.vhd
-- CHECK-NEXT:   constant work.l.c_logic = "UX01ZWLH-" (1 to 9)
-- CHECK-NEXT:   constant work.l.c_logic_hex = "A" (1 to 1)
-- CHECK-NEXT: work.s package t.vhd
-- CHECK-NEXT:   type work.s.state = range idle to done
-- CHECK-NEXT:   type work.s.mvl = range '0' to 'Z'
-- CHECK-NEXT:   type work.s.mvl_vector = array (<>)
-- CHECK-NEXT:   constant work.s.c_int = "-12" (1 to 3)
-- CHECK-NEXT:   constant work.s.c_bool = "false" (1 to 5)
-- CHECK-NEXT:   constant work.s.c_enum = "run_fast" (1 to 8)
-- CHECK-NEXT:   constant work.s.c_char = "x" (1 to 1)
-- CHECK-NEXT:   constant work.s.c_bits = "0110" (1 to 4)
-- CHECK-NEXT:   constant work.s.c_mvl = "01Z" (1 to 3)
-- CHECK-NEXT:   constant work.s.c_null_bits = "" (1 to 0)
-- CHECK-NEXT:   constant work.s.c_time = "20000000 fs" (1 to 11)
-- CHECK-NEXT:   constant work.s.c_time_unit = "1.5 ns" (1 to 6)
-- CHECK-NEXT:   constant work.s.c_real = "-1.2345e+3" (1 to 10)
-- CHECK-NEXT:   constant work.s.c_real_small = "1.0e-7" (1 to 6)
-- CHECK-NEXT:   constant work.s.c_real_digits = "3.14" (1 to 4)
-- CHECK-NEXT:   constant work.s.c_b = "101" (1 to 3)
-- CHECK-NEXT:   constant work.s.c_o = "17" (1 to 2)
-- CHECK-NEXT:   constant work.s.c_h = "15F" (1 to 3)
-- CHECK-NEXT:   constant work.s.c_h_null = "" (1 to 0)
-- CHECK-NEXT:   constant work.s.c_hex_alias = "C3" (1 to 2)
-- CHECK-NEXT:   constant work.s.c_oct_alias = "17" (1 to 2)
-- CHECK-NEXT:   constant work.s.c_format : deferred (unsupported)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package s is
  type state is (idle, run_fast, done);
  type mvl is ('0', '1', 'Z');
  type mvl_vector is array (natural range <>) of mvl;
  -- TO_STRING of a scalar is its image; of a one-dimensional array of a
  -- character type it is the elements' character literals (LRM 5.2.6, 5.3.2.4).
  constant c_int : string := to_string(-12);
  constant c_bool : string := to_string(false);
  constant c_enum : string := to_string(run_fast);
  constant c_char : string := to_string('x');
  constant c_bits : string := to_string(bit_vector'("0110"));
  constant c_mvl : string := to_string(mvl_vector'("01Z"));
  constant c_null_bits : string := to_string(bit_vector'(""));
  constant c_time : string := to_string(20 ns);
  constant c_time_unit : string := to_string(1500 ps, ns);
  constant c_real : string := to_string(-1234.5);
  constant c_real_small : string := to_string(1.0e-7);
  constant c_real_digits : string := to_string(3.14159, 2);
  -- TO_BSTRING, TO_OSTRING and TO_HSTRING of a BIT_VECTOR; the octal and
  -- hexadecimal forms pad on the left with zeros, in upper case.
  constant c_b : string := to_bstring(bit_vector'("101"));
  constant c_o : string := to_ostring(bit_vector'("1111"));
  constant c_h : string := to_hstring(bit_vector'(b"1010_1111_1"));
  constant c_h_null : string := to_hstring(bit_vector'(""));
  constant c_hex_alias : string := to_hex_string(bit_vector'(x"c3"));
  constant c_oct_alias : string := to_octal_string(bit_vector'(o"17"));
  -- TO_STRING with a FORMAT is not evaluated.
  constant c_format : string := to_string(1.5, "%.3f");
end package;
library ieee;
use ieee.std_logic_1164.all;
package l is
  constant c_logic : string := to_string(std_ulogic_vector'("UX01ZWLH-"));
  constant c_logic_hex : string := to_hstring(std_ulogic_vector'("1010"));
end package;
