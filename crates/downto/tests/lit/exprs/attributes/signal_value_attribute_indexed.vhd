-- 'LAST_VALUE and 'DRIVING_VALUE are functions without a parameter (LRM
-- 16.2.4), so an expression after them belongs to a call of a function
-- without parameters and indexes the value it returns (LRM 8.6, 9.3.4,
-- 8.4): an element of a one-dimensional array signal's last or driving
-- value, itself indexable again. NVC 1.23.1 accepts it; GHDL 6.1.0 fails
-- with an internal error.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.lv entity t.vhd
-- CHECK-NEXT:   40..50 7 downto 0 : std.standard.integer range
-- CHECK-NEXT:   40..41 7 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   49..50 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: work.lv(a) architecture t.vhd
-- CHECK-NEXT:   114..120 0 to 3 : std.standard.integer range
-- CHECK-NEXT:   114..115 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   119..120 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   183..193 1 downto 0 : std.standard.integer range
-- CHECK-NEXT:   183..184 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   192..193 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   220..226 0 to 1 : std.standard.integer range
-- CHECK-NEXT:   220..221 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   225..226 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   246..247 s : std.standard.bit_vector
-- CHECK-NEXT:   299..309 1 downto 0 : std.standard.integer range
-- CHECK-NEXT:   299..300 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   308..309 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   324..325 b : std.standard.bit
-- CHECK-NEXT:   329..344 s'last_value(0) : std.standard.bit attribute last_value
-- CHECK-NEXT:   329..330 s : std.standard.bit_vector
-- CHECK-NEXT:   342..343 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   350..351 b : std.standard.bit
-- CHECK-NEXT:   355..379 s'last_value(s'left + 1) : std.standard.bit attribute last_value
-- CHECK-NEXT:   355..356 s : std.standard.bit_vector
-- CHECK-NEXT:   368..378 s'left + 1 : std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT:   368..374 s'left : std.standard.integer attribute left
-- CHECK-NEXT:   368..369 s : std.standard.bit_vector
-- CHECK-NEXT:   377..378 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   385..386 v : std.standard.bit_vector
-- CHECK-NEXT:   390..405 w'last_value(1) : std.standard.bit_vector attribute last_value
-- CHECK-NEXT:   390..391 w : work.lv(a).word_array
-- CHECK-NEXT:   403..404 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   411..412 b : std.standard.bit
-- CHECK-NEXT:   416..434 w'last_value(1)(0) : std.standard.bit index
-- CHECK-NEXT:   416..431 w'last_value(1) : std.standard.bit_vector attribute last_value
-- CHECK-NEXT:   416..417 w : work.lv(a).word_array
-- CHECK-NEXT:   429..430 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   432..433 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT:   440..441 b : std.standard.bit
-- CHECK-NEXT:   445..463 o'driving_value(7) : std.standard.bit attribute driving_value
-- CHECK-NEXT:   445..446 o : std.standard.bit_vector
-- CHECK-NEXT:   461..462 7 : std.standard.integer (from universal_integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity lv is
  port (o : out bit_vector(7 downto 0));
end entity;
architecture a of lv is
  signal s : bit_vector(0 to 3);
  type word_array is array (natural range <>) of bit_vector(1 downto 0);
  signal w : word_array(0 to 1);
begin
  process (s)
    variable b : bit;
    variable v : bit_vector(1 downto 0);
  begin
    b := s'last_value(0);
    b := s'last_value(s'left + 1);
    v := w'last_value(1);
    b := w'last_value(1)(0);
    b := o'driving_value(7);
  end process;
end architecture;
