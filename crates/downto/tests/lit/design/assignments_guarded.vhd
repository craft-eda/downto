-- A guarded assignment assigns while the signal GUARD is true and is
-- sensitive to it. A guarded target is disconnected otherwise, which is given
-- as an assignment of `null`, after the time a disconnection specification
-- has for the signal: one that names it, or one for the other signals of its
-- type mark (DS-8, LRM 6.4.2.3, 7.4, 11.6).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: time = std.standard.time physical (fs = 1, ps = 1000, ns = 1000000, us = 1000000000, ms = 1000000000000, sec = 1000000000000000, min = 60000000000000000, hr = 3600000000000000000) range -9223372036854775808 fs to 9223372036854775807 fs
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 3: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 4: boolean = std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 5: wired_bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 6: std.standard.time physical (fs = 1, ps = 1000, ns = 1000000, us = 1000000000, ms = 1000000000000, sec = 1000000000000000, min = 60000000000000000, hr = 3600000000000000000) range -9223372036854775808 fs to 9223372036854775807 fs
-- CHECK-NEXT: generic hold : type 0 = 3000000 fs at
-- CHECK-NEXT: port en : in type 1, unresolved at
-- CHECK-NEXT: port a : in type 1, unresolved at
-- CHECK-NEXT: port b : in type 1, unresolved at
-- CHECK-NEXT: signal p : type 1, unresolved at
-- CHECK-NEXT: signal q : type 1, unresolved at
-- CHECK-NEXT: signal line : type 1, resolved by work.top(rtl).wired[std.standard.bit_vector return std.standard.bit], bus at
-- CHECK-NEXT: block 1 outer in 0: block guarded by (en = '1') : type 3 at
-- CHECK-NEXT: signal guard : type 3, unresolved at
-- CHECK-NEXT: block 2 inner in 1: block at
-- CHECK-NEXT: signal guard : type 4, unresolved at
-- CHECK-NEXT: block 3 timed in 0: block guarded by (en = '0') : type 3 at
-- CHECK-NEXT: signal guard : type 3, unresolved at
-- CHECK-NEXT: signal late : type 5, resolved by work.top(rtl).wired[std.standard.bit_vector return std.standard.bit], register at
-- CHECK-NEXT: signal later : type 5, resolved by work.top(rtl).wired[std.standard.bit_vector return std.standard.bit], register at
-- CHECK-NEXT: signal other : type 1, resolved by work.top(rtl).wired[std.standard.bit_vector return std.standard.bit], register at
-- CHECK-NEXT: process in block 1: assignment on a, guard at
-- CHECK-NEXT: if guard
-- CHECK-NEXT: p <= a
-- CHECK-NEXT: process in block 1: assignment on a, b, guard at
-- CHECK-NEXT: if guard
-- CHECK-NEXT: if (b = '1') : type 3
-- CHECK-NEXT: line <= a
-- CHECK-NEXT: else
-- CHECK-NEXT: line <= b
-- CHECK-NEXT: else
-- CHECK-NEXT: line <= null
-- CHECK-NEXT: process in block 2: assignment on b, guard at
-- CHECK-NEXT: if guard
-- CHECK-NEXT: q <= b
-- CHECK-NEXT: process in block 3: assignment on a, guard at
-- CHECK-NEXT: if guard
-- CHECK-NEXT: late <= a
-- CHECK-NEXT: else
-- CHECK-NEXT: late <= null after 1000000 fs
-- CHECK-NEXT: process in block 3: assignment on a, guard at
-- CHECK-NEXT: if guard
-- CHECK-NEXT: later <= a
-- CHECK-NEXT: else
-- CHECK-NEXT: later <= null after 6000000 fs
-- CHECK-NEXT: process in block 3: assignment on a, guard at
-- CHECK-NEXT: if guard
-- CHECK-NEXT: other <= a
-- CHECK-NEXT: else
-- CHECK-NEXT: other <= null
-- FILE: t.vhd
entity top is
  generic (hold : time := 3 ns);
  port (en, a, b : in bit);
end entity;
architecture rtl of top is
  function wired(d : bit_vector) return bit is
  begin
    return '0';
  end function;
  subtype wired_bit is wired bit;
  signal p, q : bit;
  signal line : wired bit bus;
begin
  outer : block (en = '1') is
  begin
    p <= guarded a;
    line <= guarded a when b = '1' else b;
    inner : block is
      signal guard : boolean;
    begin
      q <= guarded b;
    end block;
  end block;
  timed : block (en = '0') is
    signal late, later : wired_bit register;
    signal other : wired bit register;
    disconnect late : wired_bit after 1 ns;
    disconnect others : wired_bit after 2 * hold;
  begin
    late <= guarded a;
    later <= guarded a;
    other <= guarded a;
  end block;
end architecture;
