-- A READ without a GOOD parameter that cannot read a value of its type
-- from the line is an error (LRM 16.4, DT0452): an INTEGER, a BOOLEAN, a
-- BIT_VECTOR longer than the line, hexadecimal digits, a TIME with an
-- unknown unit and a STRING longer than the line. A UNIT that is not one of
-- the units of TIME is an error for WRITE (16.4) and for TO_STRING (5.2.6),
-- DT0453. The ok_ constants are the clean twins. NVC 1.23.1 and GHDL 6.1.0
-- give the values of the ok_ constants and stop with an error for each
-- bad_ constant.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.c package t.vhd
-- CHECK-NEXT: work.c package body t.vhd
-- CHECK-NEXT: work.u package t.vhd
-- CHECK-NEXT:   constant work.u.ok_int = -17
-- CHECK-NEXT:   constant work.u.bad_int : error
-- CHECK-NEXT:   constant work.u.ok_bool = true
-- CHECK-NEXT:   constant work.u.bad_bool : error
-- CHECK-NEXT:   constant work.u.ok_vec = "1001" (1 to 4)
-- CHECK-NEXT:   constant work.u.bad_vec : error
-- CHECK-NEXT:   constant work.u.ok_hex = "11110000" (1 to 8)
-- CHECK-NEXT:   constant work.u.bad_hex : error
-- CHECK-NEXT:   constant work.u.ok_time = 4000 fs
-- CHECK-NEXT:   constant work.u.bad_time : error
-- CHECK-NEXT:   constant work.u.ok_str = "abc" (1 to 3)
-- CHECK-NEXT:   constant work.u.bad_str : error
-- CHECK-NEXT:   constant work.u.ok_unit = "2000 ps" (1 to 7)
-- CHECK-NEXT:   constant work.u.bad_unit : error
-- CHECK-NEXT:   constant work.u.ok_unit_string = "3 ns" (1 to 4)
-- CHECK-NEXT:   constant work.u.bad_unit_string : error
-- CHECK-NEXT: t.vhd:1990..2004: error[DT0452]: cannot read an INTEGER from the line, in the call of int_read
-- CHECK-NEXT: t.vhd:639..649: note: evaluation stopped here
-- CHECK-NEXT: t.vhd:2090..2108: error[DT0452]: cannot read a BOOLEAN from the line, in the call of bool_read
-- CHECK-NEXT: t.vhd:818..828: note: evaluation stopped here
-- CHECK-NEXT: t.vhd:2197..2211: error[DT0452]: cannot read a BIT_VECTOR from the line, in the call of vec_read
-- CHECK-NEXT: t.vhd:1010..1020: note: evaluation stopped here
-- CHECK-NEXT: t.vhd:2298..2312: error[DT0452]: cannot read hexadecimal digits from the line, in the call of hex_read
-- CHECK-NEXT: t.vhd:1202..1213: note: evaluation stopped here
-- CHECK-NEXT: t.vhd:2392..2414: error[DT0452]: cannot read a TIME from the line, in the call of time_read
-- CHECK-NEXT: t.vhd:1376..1386: note: evaluation stopped here
-- CHECK-NEXT: t.vhd:2494..2508: error[DT0452]: cannot read a STRING from the line, in the call of str_read
-- CHECK-NEXT: t.vhd:1560..1570: note: evaluation stopped here
-- CHECK-NEXT: t.vhd:2586..2597: error[DT0453]: UNIT 2000 fs is not one of the units of TIME, in the call of timed
-- CHECK-NEXT: t.vhd:1711..1712: note: evaluation stopped here
-- CHECK-NEXT: t.vhd:2696..2715: error[DT0453]: UNIT 10000000 fs is not one of the units of TIME, in the call of timed_string
-- CHECK-NEXT: t.vhd:1842..1843: note: evaluation stopped here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
use std.textio.all;
package c is
  impure function int_read(s : string) return integer;
  impure function bool_read(s : string) return boolean;
  impure function vec_read(s : string) return bit_vector;
  impure function hex_read(s : string) return bit_vector;
  impure function time_read(s : string) return time;
  impure function str_read(s : string) return string;
  impure function timed(u : time) return string;
  impure function timed_string(u : time) return string;
end package;
package body c is
  impure function int_read(s : string) return integer is
    variable l : line := new string'(s);
    variable n : integer;
  begin
    read(l, n);
    return n;
  end function;
  impure function bool_read(s : string) return boolean is
    variable l : line := new string'(s);
    variable b : boolean;
  begin
    read(l, b);
    return b;
  end function;
  impure function vec_read(s : string) return bit_vector is
    variable l : line := new string'(s);
    variable v : bit_vector(1 to 4);
  begin
    read(l, v);
    return v;
  end function;
  impure function hex_read(s : string) return bit_vector is
    variable l : line := new string'(s);
    variable v : bit_vector(1 to 8);
  begin
    hread(l, v);
    return v;
  end function;
  impure function time_read(s : string) return time is
    variable l : line := new string'(s);
    variable t : time;
  begin
    read(l, t);
    return t;
  end function;
  impure function str_read(s : string) return string is
    variable l : line := new string'(s);
    variable v : string(1 to 3);
  begin
    read(l, v);
    return v;
  end function;
  impure function timed(u : time) return string is
    variable l : line;
  begin
    write(l, 2 ns, unit => u);
    return l.all;
  end function;
  impure function timed_string(u : time) return string is
  begin
    return to_string(3 ns, u);
  end function;
end package body;
use work.c.all;
package u is
  constant ok_int : integer := int_read(" -17");
  constant bad_int : integer := int_read("x1");
  constant ok_bool : boolean := bool_read("true");
  constant bad_bool : boolean := bool_read("truth");
  constant ok_vec : bit_vector := vec_read("1001");
  constant bad_vec : bit_vector := vec_read("10");
  constant ok_hex : bit_vector := hex_read("f0");
  constant bad_hex : bit_vector := hex_read("g0");
  constant ok_time : time := time_read("4 ps");
  constant bad_time : time := time_read("4 parsecs");
  constant ok_str : string := str_read("abc");
  constant bad_str : string := str_read("ab");
  constant ok_unit : string := timed(1 ps);
  constant bad_unit : string := timed(2 ps);
  constant ok_unit_string : string := timed_string(1 ns);
  constant bad_unit_string : string := timed_string(10 ns);
end package;
