-- A call of a function with one element is a conversion of the actual where the
-- element is a name, with the formal written or not, for a variable of mode
-- inout as for a signal: the variable is what the conversion is of (DS-10, LRM
-- 4.2.2.1, 6.5.7.1, 9.3.4).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: port d : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port q : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port r : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0: process on d at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: variable a : type 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: variable b : type 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: call subprogram 1(subprogram 0(a), d)
-- CHECK-NEXT: call subprogram 1(subprogram 0(b), d)
-- CHECK-NEXT: q <= a
-- CHECK-NEXT: r <= b
-- CHECK-NEXT: subprogram 0: function work.top(rtl).inverse[std.standard.bit return std.standard.bit] return type 0 in block 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: parameter x : constant in type 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: return value (not x) : type 1
-- CHECK-NEXT: subprogram 1: procedure work.top(rtl).put[std.standard.bit, std.standard.bit] in block 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: parameter v : variable inout type 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: parameter w : constant in type 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: v := w
-- FILE: t.vhd
entity top is
  port (d : in bit; q, r : out bit);
end entity;
architecture rtl of top is
  function inverse (x : bit) return bit is
  begin
    return not x;
  end function;
  procedure put (v : inout bit; w : in bit) is
  begin
    v := w;
  end procedure;
begin
  process (all)
    variable a, b : bit;
  begin
    put(v => inverse(a), w => d);
    put(v => inverse(x => b), w => d);
    q <= a;
    r <= b;
  end process;
end architecture;
