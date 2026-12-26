-- `others` and `all` are for the guarded signals of one type mark, by any
-- name of it. A specification for a part of a signal says nothing of the
-- other signals (DS-8, LRM 6.6.2, 7.4).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 1 range 1 downto 0) of type 0
-- CHECK-NEXT: type 3: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 4: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 5: wa = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 6: wb = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 7: wv = std.standard.bit_vector array (type 1 range 1 downto 0) of type 0
-- CHECK-NEXT: type 8: std.standard.time physical (fs = 1, ps = 1000, ns = 1000000, us = 1000000000, ms = 1000000000000, sec = 1000000000000000, min = 60000000000000000, hr = 3600000000000000000) range -9223372036854775808 fs to 9223372036854775807 fs
-- CHECK-NEXT: port a : in type 0, unresolved at
-- CHECK-NEXT: port v : in type 2, unresolved at
-- CHECK-NEXT: block 1 two in 0: block guarded by (a = '1') : type 4 at
-- CHECK-NEXT: signal guard : type 4, unresolved at
-- CHECK-NEXT: signal x : type 5, resolved by work.top(rtl).wired[std.standard.bit_vector return std.standard.bit], register at
-- CHECK-NEXT: signal y : type 6, resolved by work.top(rtl).wired[std.standard.bit_vector return std.standard.bit], register at
-- CHECK-NEXT: signal z : type 7, elements resolved by work.top(rtl).wired[std.standard.bit_vector return std.standard.bit], register at
-- CHECK-NEXT: process in block 1: assignment on a, guard at
-- CHECK-NEXT: if guard
-- CHECK-NEXT: x <= a
-- CHECK-NEXT: else
-- CHECK-NEXT: x <= null after 1000000 fs
-- CHECK-NEXT: process in block 1: assignment on a, guard at
-- CHECK-NEXT: if guard
-- CHECK-NEXT: y <= a
-- CHECK-NEXT: else
-- CHECK-NEXT: y <= null after 2000000 fs
-- CHECK-NEXT: process in block 1: assignment on v, guard at
-- CHECK-NEXT: if guard
-- CHECK-NEXT: z <= v
-- CHECK-NEXT: else
-- CHECK-NEXT: z <= null
-- FILE: t.vhd
entity top is
  port (a : in bit; v : in bit_vector(1 downto 0));
end entity;
architecture rtl of top is
  function wired(d : bit_vector) return bit is
  begin
    return '0';
  end function;
  subtype wa is wired bit;
  subtype wb is wired bit;
  alias wc is wb;
  subtype wv is (wired) bit_vector(1 downto 0);
begin
  two : block (a = '1') is
    signal x : wa register;
    signal y : wb register;
    signal z : wv register;
    disconnect others : wa after 1 ns;
    disconnect all : wc after 2 ns;
  begin
    x <= guarded a;
    y <= guarded a;
    z <= guarded v;
  end block;
end architecture;
