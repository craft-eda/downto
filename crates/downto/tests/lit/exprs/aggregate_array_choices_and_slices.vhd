-- The choices of an array aggregate are of the index type: values, discrete
-- ranges and a type mark; a positional value or one whose choice is a
-- discrete range may be of the type of the aggregate itself (LRM 9.3.3.3).
-- Both reference tools accept it.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 72..77 color : work.p.color range
-- CHECK-NEXT: 116..145 (red => 1, green | blue => 2) : work.p.table
-- CHECK-NEXT: 117..120 red : work.p.color via work.p.red
-- CHECK-NEXT: 124..125 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 127..132 green : work.p.color via work.p.green
-- CHECK-NEXT: 135..139 blue : work.p.color via work.p.blue
-- CHECK-NEXT: 143..144 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 172..184 (color => 0) : work.p.table
-- CHECK-NEXT: 173..178 color : work.p.color range
-- CHECK-NEXT: 182..183 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 211..243 (red to green => 7, others => 8) : work.p.table
-- CHECK-NEXT: 212..224 red to green : work.p.color range
-- CHECK-NEXT: 212..215 red : work.p.color via work.p.red
-- CHECK-NEXT: 219..224 green : work.p.color via work.p.green
-- CHECK-NEXT: 228..229 7 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 241..242 8 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 272..278 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 272..273 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 277..278 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 283..299 ("01", '1', '0') : std.standard.bit_vector
-- CHECK-NEXT: 284..288 "01" : std.standard.bit_vector
-- CHECK-NEXT: 290..293 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT: 295..298 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NEXT: 328..334 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 328..329 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 333..334 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 339..369 (0 to 1 => "10", 2 | 3 => '1') : std.standard.bit_vector
-- CHECK-NEXT: 340..346 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 340..341 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 345..346 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 350..354 "10" : std.standard.bit_vector
-- CHECK-NEXT: 356..357 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 360..361 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 365..368 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NEXT: 398..404 0 to 3 : std.standard.integer range
-- CHECK-NEXT: 398..399 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 403..404 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 409..436 (b1(0 to 1), others => '0') : std.standard.bit_vector
-- CHECK-NEXT: 410..420 b1(0 to 1) : std.standard.bit_vector slice
-- CHECK-NEXT: 410..412 b1 : std.standard.bit_vector
-- CHECK-NEXT: 413..419 0 to 1 : std.standard.integer range
-- CHECK-NEXT: 413..414 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 418..419 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 432..435 '0' : std.standard.bit via std.standard.'0'[1]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type color is (red, green, blue);
  type table is array (color) of integer;
  constant t1 : table := (red => 1, green | blue => 2);
  constant t2 : table := (color => 0);
  constant t3 : table := (red to green => 7, others => 8);
  constant b1 : bit_vector(0 to 3) := ("01", '1', '0');
  constant b2 : bit_vector(0 to 3) := (0 to 1 => "10", 2 | 3 => '1');
  constant b3 : bit_vector(0 to 3) := (b1(0 to 1), others => '0');
end;
