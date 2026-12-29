-- The parameter of the loop of a resolution function has more uses than to select
-- the input, by its expanded name too (LRM 8.3). What a name denotes decides, not
-- how it is written (WS-10, LRM 14.7.3.2).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: sources of h2: item 0, item 1; by work.p.third[work.p.bits return std.standard.bit]
-- CHECK-NEXT: 0: nothing, '0' to 1, '1' to 2
-- CHECK-NEXT: 1: nothing, '0' to 3, '1' to 4
-- CHECK-NEXT: 2: nothing, '0' '1' to 4
-- CHECK-NEXT: 3: '0'
-- CHECK-NEXT: 4: '1'
-- CHECK-NEXT: sources of h3: item 2, item 3, item 4; by work.p.third[work.p.bits return std.standard.bit]
-- CHECK-NEXT: 0: nothing, '0' to 1, '1' to 2
-- CHECK-NEXT: 1: nothing, '0' to 3, '1' to 4
-- CHECK-NEXT: 2: nothing, '0' '1' to 4
-- CHECK-NEXT: 3: '0', '0' '1' to 4
-- CHECK-NEXT: 4: '1', '0' '1' to 4
-- CHECK-NEXT: sources of l1: item 5; refused
-- CHECK-NEXT: sources of l2: item 6, item 7; refused
-- CHECK-NEXT: sources of x3: item 8, item 9, item 10; by work.p.twice[work.p.bits return std.standard.bit]
-- CHECK-NEXT: 0: nothing, '0' to 1, '1' to 2
-- CHECK-NEXT: 1: nothing, '0' to 3, '1' to 4
-- CHECK-NEXT: 2: nothing, '1' to 3, '0' to 4
-- CHECK-NEXT: 3: '0', '0' to 3, '1' to 4
-- CHECK-NEXT: 4: '1', '1' to 3, '0' to 4
-- CHECK-NEXT: sources of y1: item 11; refused
-- CHECK-NEXT: sources of y2: item 12, item 13; refused
-- CHECK-NEXT: signal l1: refused (limit) at t.vhd:{{[0-9.]+}}: it is resolved by work.p.late[work.p.bits return std.standard.bit], and to try it for every index range of a single source, which the text leaves open (LRM 14.7.3.2), takes more than 1048576 steps
-- CHECK-NEXT: signal l2: refused (resolution) at t.vhd:{{[0-9.]+}}: it is resolved by work.p.late[work.p.bits return std.standard.bit], which depends on the order of its sources, which the text leaves open (LRM 4.6, 14.7.3.2)
-- CHECK-NEXT: signal y1: refused (limit) at t.vhd:{{[0-9.]+}}: it is resolved by work.p.other[work.p.bits return std.standard.bit], and to try it for every index range of a single source, which the text leaves open (LRM 14.7.3.2), takes more than 1048576 steps
-- CHECK-NEXT: signal y2: refused (resolution) at t.vhd:{{[0-9.]+}}: it is resolved by work.p.other[work.p.bits return std.standard.bit], which depends on the order of its sources, which the text leaves open (LRM 4.6, 14.7.3.2)
-- FILE: t.vhd
package p is
  type bits is array (natural range <>) of bit;
  function third(s : bits) return bit;
  function late(s : bits) return bit;
  function twice(s : bits) return bit;
  function other(s : bits) return bit;
end package;
package body p is
  -- '1' if there is a third one.
  function third(s : bits) return bit is
    variable r : bit := '0';
  begin
    l : for i in s'range loop
      r := r or s(i);
      if l.i = 2 then r := '1'; end if;
    end loop;
    return r;
  end function;
  -- The second one is looked at alone.
  function late(s : bits) return bit is
    variable r : bit := '0';
  begin
    l : for i in s'range loop
      if l.i = 1 then r := s(l.i); end if;
    end loop;
    return r;
  end function;
  -- The loop inside has a parameter of the same name.
  function twice(s : bits) return bit is
    variable r : bit := '0';
  begin
    l : for i in s'range loop
      for i in s'range loop
        if l.i = i then r := r xor s(i); end if;
      end loop;
    end loop;
    return r;
  end function;
  -- What reads the inputs is another function, and an alias.
  function other(s : bits) return bit is
    alias t : bits(1 to s'length) is s;
    variable r : bit := '0';
    function second return bit is begin
      if s'length > 1 then return t(2); end if;
      return '0';
    end function;
  begin
    for i in s'range loop r := r or s(i); end loop;
    return r and not second;
  end function;
end package body;
use work.p.all;
entity top is port (a, b, c : in bit); end entity;
architecture rtl of top is
  signal h2, h3 : third bit;
  signal l1, l2 : late bit;
  signal x3 : twice bit;
  signal y1, y2 : other bit;
begin
  h2 <= a; h2 <= b;
  h3 <= a; h3 <= b; h3 <= c;
  l1 <= a;
  l2 <= a; l2 <= b;
  x3 <= a; x3 <= b; x3 <= c;
  y1 <= a;
  y2 <= a; y2 <= b;
end architecture;
