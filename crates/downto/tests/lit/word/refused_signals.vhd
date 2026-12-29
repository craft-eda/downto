-- A signal is refused, and its items stay, where the function depends on what
-- the text leaves open: the order of the sources, and the index range for one
-- value or for none. So it is where the values cannot all be tried, the
-- function is of a package instance, or a source is no legal one (WS-10, WS-12,
-- LRM 4.6, 6.4.2.3, 14.7.3.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: sources of s1: item 0, item 1; refused
-- CHECK-NEXT: sources of s2: item 2, item 3; refused
-- CHECK-NEXT: sources of s3: item 5; refused
-- CHECK-NEXT: sources of s4: item 18, item 19; refused
-- CHECK-NEXT: sources of s5: item 6, item 7; refused
-- CHECK-NEXT: sources of s6: item 8, item 9, item 10; refused
-- CHECK-NEXT: sources of s7: item 11, item 12; refused
-- CHECK-NEXT: sources of s8: item 13, item 14; refused
-- CHECK-NEXT: sources of t1: item 15, item 16; refused
-- CHECK-NEXT: sources of t2: item 4; by work.p.last[work.p.wires return work.p.wire]
-- CHECK-NEXT: 0: 'Z', 'Z' to 0, '0' to 1, '1' to 2
-- CHECK-NEXT: 1: '0'
-- CHECK-NEXT: 2: '1'
-- CHECK-NEXT: sources of work.p.common: item 17; refused
-- CHECK-NEXT: signal s1: refused (resolution) at t.vhd:{{[0-9.]+}}: it is resolved by work.p.first[work.p.wires return work.p.wire], which depends on the order of its sources, which the text leaves open (LRM 4.6, 14.7.3.2)
-- CHECK-NEXT: signal s2: refused (resolution) at t.vhd:{{[0-9.]+}}: it is resolved by work.p.last[work.p.wires return work.p.wire], which depends on the order of its sources, which the text leaves open (LRM 4.6, 14.7.3.2)
-- CHECK-NEXT: signal s3: refused (resolution) at t.vhd:{{[0-9.]+}}: it is resolved by work.p.place[work.p.wires return work.p.wire], which depends on the index value of a single source, which the text leaves open (LRM 14.7.3.2)
-- CHECK-NEXT: signal s4: refused (resolution) at t.vhd:{{[0-9.]+}}: it is resolved by work.p.none[work.p.wires return work.p.wire], which can depend on the index range of an array without elements, which the text leaves open (LRM 4.6, 14.7.3.2)
-- CHECK-NEXT: signal s5: refused (resolution) at t.vhd:{{[0-9.]+}}: it is resolved by work.p.fails[work.p.wires return work.p.wire], which has no static result for some of the values that its sources can have
-- CHECK-NEXT: signal s6: refused (resolution) at t.vhd:{{[0-9.]+}}: it is resolved by work.p.three[work.p.short return work.p.wire], which has a parameter whose index subtype has fewer values than there are sources, 3 (LRM 6.4.2.3)
-- CHECK-NEXT: signal s7: refused (resolution) at t.vhd:{{[0-9.]+}}: it is resolved as a whole, and a source does not have each element of it once (LRM 6.4.2.3)
-- CHECK-NEXT: signal s8: refused (limit) at t.vhd:{{[0-9.]+}}: it is resolved by work.p.sum[std.standard.integer_vector return std.standard.integer], and to try it for every choice of values takes more than 1048576 steps
-- CHECK-NEXT: signal t1: refused (resolution) at t.vhd:{{[0-9.]+}}: it is resolved by work.gi.wired[work.g.bits return std.standard.bit], a function of a package instance
-- CHECK-NEXT: signal work.p.common: refused (resolution) at t.vhd:{{[0-9.]+}}: it is resolved by work.p.first[work.p.wires return work.p.wire], and other units can have sources of it
-- FILE: t.vhd
package p is
  type wire is ('0', '1', 'Z');
  type wires is array (natural range <>) of wire;
  function first(s : wires) return wire;
  function last(s : wires) return wire;
  function place(s : wires) return wire;
  function none(s : wires) return wire;
  function fails(s : wires) return wire;
  type few is range 0 to 1;
  type short is array (few range <>) of wire;
  function three(s : short) return wire;
  type pair is record a, b : wire; end record;
  type pairs is array (natural range <>) of pair;
  function join(s : pairs) return pair;
  function sum(s : integer_vector) return integer;
  function high(s : real_vector) return real;
  subtype narrow is wire range '0' to '1';
  signal common : first wire;
end package;
package body p is
  function first(s : wires) return wire is begin
    return s(s'left);
  end function;
  function last(s : wires) return wire is variable r : wire := 'Z'; begin
    for i in s'range loop r := s(i); end loop;
    return r;
  end function;
  function place(s : wires) return wire is begin
    if s'low = 0 then return '1'; end if;
    return '0';
  end function;
  function none(s : wires) return wire is variable r : wire := 'Z'; begin
    if s'high = 0 then return '0'; end if;
    for i in s'range loop if s(i) = '0' then r := '0'; end if; end loop;
    return r;
  end function;
  function fails(s : wires) return wire is begin
    for i in s'range loop
      assert s(i) /= 'Z' severity failure;
    end loop;
    return '1';
  end function;
  function three(s : short) return wire is begin
    for i in s'range loop if s(i) = '0' then return '0'; end if; end loop;
    return '1';
  end function;
  function join(s : pairs) return pair is variable r : pair := ('1', '1'); begin
    for i in s'range loop
      if s(i).a = '0' then r.a := '0'; end if;
      if s(i).b = '0' then r.b := '0'; end if;
    end loop;
    return r;
  end function;
  function sum(s : integer_vector) return integer is variable r : integer := 0; begin
    for i in s'range loop r := r + s(i); end loop;
    return r;
  end function;
  function high(s : real_vector) return real is variable r : real := 0.0; begin
    for i in s'range loop r := maximum(r, s(i)); end loop;
    return r;
  end function;
end package body;
package g is
  generic (n : integer);
  type bits is array (natural range <>) of bit;
  function wired(s : bits) return bit;
end package;
package body g is
  function wired(s : bits) return bit is begin
    for i in s'range loop if s(i) = '1' then return '1'; end if; end loop;
    return '0';
  end function;
end package body;
package gi is new work.g generic map (n => 1);
use work.p.all;
use work.gi.all;
entity top is
  port (a, b, c : in wire; e : in boolean; k : in integer; x, y : in bit; z : in real);
end entity;
architecture rtl of top is
  signal s1 : first wire;
  signal s2 : last wire;
  signal s3 : place wire;
  signal s4 : none wire bus;
  signal s5 : fails wire;
  signal s6 : three wire;
  signal s7 : join pair;
  signal s8 : sum integer;
  signal s9 : high real;
  signal t1 : wired bit;
  signal t2 : last wire;
begin
  s1 <= a; s1 <= b;
  s2 <= a; s2 <= b;
  -- One source has no order.
  t2 <= a;
  s3 <= a;
  g : block (e) is begin s4 <= guarded a; s4 <= guarded b; end block;
  s5 <= a; s5 <= b;
  s6 <= a; s6 <= b; s6 <= c;
  s7.a <= a; s7 <= (a, b);
  s8 <= k; s8 <= 1;
  t1 <= x; t1 <= y;
  common <= a;
end architecture;
