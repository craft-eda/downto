-- MINIMUM, MAXIMUM and TO_STRING are predefined for the universal types (LRM 5.2.6, 9.5,
-- 16.3). With other integer and floating-point types visible, a call that needs no
-- implicit conversion is the one interpretation of its context, and a universal result
-- that is no literal, attribute or quotient does not convert (LRM 9.3.6, 12.5).
-- RUN: downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.top entity t.vhd
-- CHECK-NEXT: work.top(rtl) architecture t.vhd
-- CHECK-NEXT: 75..82 0 to 10 : universal_integer range
-- CHECK-NEXT: 75..76 0 : universal_integer
-- CHECK-NEXT: 80..82 10 : universal_integer
-- CHECK-NEXT: 106..117 0.0 to 10.0 : universal_real range
-- CHECK-NEXT: 106..109 0.0 : universal_real
-- CHECK-NEXT: 113..117 10.0 : universal_real
-- CHECK-NEXT: 142..146 5 ns : std.standard.time
-- CHECK-NEXT: 171..175 7 ns : std.standard.time
-- CHECK-NEXT: 203..204 9 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 232..244 to_string(5) : std.standard.string via implicit to_string [universal_integer] of universal_integer
-- CHECK-NEXT: 242..243 5 : universal_integer
-- CHECK-NEXT: 272..291 to_string(t / 1 ns) : std.standard.string via implicit to_string [universal_integer] of universal_integer
-- CHECK-NEXT: 282..290 t / 1 ns : universal_integer via implicit "/" [std.standard.time, std.standard.time] of std.standard.time
-- CHECK-NEXT: 282..283 t : std.standard.time
-- CHECK-NEXT: 286..290 1 ns : std.standard.time
-- CHECK-NEXT: 319..334 to_string(-1.5) : std.standard.string via implicit to_string [universal_real] of universal_real
-- CHECK-NEXT: 329..333 -1.5 : universal_real via implicit "-" [universal_real] of universal_real
-- CHECK-NEXT: 330..333 1.5 : universal_real
-- CHECK-NEXT: 362..387 std.standard.to_string(6) : std.standard.string via implicit to_string [universal_integer] of universal_integer
-- CHECK-NEXT: 385..386 6 : universal_integer
-- CHECK-NEXT: 415..427 to_string(n) : std.standard.string via implicit to_string [std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 425..426 n : std.standard.integer
-- CHECK-NEXT: 456..473 minimum(5, 6) = 5 : std.standard.boolean via implicit "=" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 456..469 minimum(5, 6) : universal_integer via implicit minimum [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 464..465 5 : universal_integer
-- CHECK-NEXT: 467..468 6 : universal_integer
-- CHECK-NEXT: 472..473 5 : universal_integer
-- CHECK-NEXT: 502..533 minimum(t / 1 ns, u / 1 ns) < 3 : std.standard.boolean via implicit "<" [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 502..529 minimum(t / 1 ns, u / 1 ns) : universal_integer via implicit minimum [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 510..518 t / 1 ns : universal_integer via implicit "/" [std.standard.time, std.standard.time] of std.standard.time
-- CHECK-NEXT: 510..511 t : std.standard.time
-- CHECK-NEXT: 514..518 1 ns : std.standard.time
-- CHECK-NEXT: 520..528 u / 1 ns : universal_integer via implicit "/" [std.standard.time, std.standard.time] of std.standard.time
-- CHECK-NEXT: 520..521 u : std.standard.time
-- CHECK-NEXT: 524..528 1 ns : std.standard.time
-- CHECK-NEXT: 532..533 3 : universal_integer
-- CHECK-NEXT: 562..585 maximum(1.5, 2.5) > 2.0 : std.standard.boolean via implicit ">" [universal_real, universal_real] of universal_real
-- CHECK-NEXT: 562..579 maximum(1.5, 2.5) : universal_real via implicit maximum [universal_real, universal_real] of universal_real
-- CHECK-NEXT: 570..573 1.5 : universal_real
-- CHECK-NEXT: 575..578 2.5 : universal_real
-- CHECK-NEXT: 582..585 2.0 : universal_real
-- CHECK-NEXT: 614..627 minimum(5, 6) : std.standard.integer via implicit minimum [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 622..623 5 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 625..626 6 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 655..668 maximum(5, 6) : work.top(rtl).small via implicit maximum [work.top(rtl).small, work.top(rtl).small] of work.top(rtl).small
-- CHECK-NEXT: 663..664 5 : work.top(rtl).small (from universal_integer)
-- CHECK-NEXT: 666..667 6 : work.top(rtl).small (from universal_integer)
-- CHECK-NEXT: 696..713 minimum(1.5, 2.5) : work.top(rtl).ratio via implicit minimum [work.top(rtl).ratio, work.top(rtl).ratio] of work.top(rtl).ratio
-- CHECK-NEXT: 704..707 1.5 : work.top(rtl).ratio (from universal_real)
-- CHECK-NEXT: 709..712 2.5 : work.top(rtl).ratio (from universal_real)
-- CHECK-NEXT: 743..765 integer(maximum(2, 3)) : std.standard.integer conversion
-- CHECK-NEXT: 751..764 maximum(2, 3) : universal_integer via implicit maximum [universal_integer, universal_integer] of universal_integer
-- CHECK-NEXT: 759..760 2 : universal_integer
-- CHECK-NEXT: 762..763 3 : universal_integer
-- CHECK-NEXT: 795..812 minimum(5, n) = 5 : std.standard.boolean via implicit "=" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 795..808 minimum(5, n) : std.standard.integer via implicit minimum [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 803..804 5 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 806..807 n : std.standard.integer
-- CHECK-NEXT: 811..812 5 : std.standard.integer (from universal_integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  type small is range 0 to 10;
  type ratio is range 0.0 to 10.0;
  constant t : time := 5 ns;
  constant u : time := 7 ns;
  constant n : integer := 9;
  constant c1 : string := to_string(5);
  constant c2 : string := to_string(t / 1 ns);
  constant c3 : string := to_string(-1.5);
  constant c4 : string := std.standard.to_string(6);
  constant c5 : string := to_string(n);
  constant c6 : boolean := minimum(5, 6) = 5;
  constant c7 : boolean := minimum(t / 1 ns, u / 1 ns) < 3;
  constant c8 : boolean := maximum(1.5, 2.5) > 2.0;
  constant c9 : integer := minimum(5, 6);
  constant c10 : small := maximum(5, 6);
  constant c11 : ratio := minimum(1.5, 2.5);
  constant c12 : integer := integer(maximum(2, 3));
  constant c13 : boolean := minimum(5, n) = 5;
begin
end architecture;
