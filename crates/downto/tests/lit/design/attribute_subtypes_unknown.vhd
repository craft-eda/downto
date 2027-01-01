-- A subtype that 'SUBTYPE or 'ELEMENT denotes is unknown where the index range
-- is that of a slice, one that no element of the value gives (LRM 5.3.2.2 b),
-- or one that a parameter has only when it is called (DS-12).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK-NEXT: unit 0: work.top(rtl)
-- CHECK-NEXT: entity t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: architecture t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 7 downto 0) of type 1
-- CHECK-NEXT: type 3: bit_vector = std.standard.bit_vector array (type 0 range unknown 0) of type 1
-- CHECK-NEXT: type 4: words = work.top(rtl).words array (type 0 range 1 to 0) of type 3
-- CHECK-NEXT: type 5: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 6: std.standard.bit_vector array (type 0 range <>) of type 1
-- CHECK-NEXT: type 7: bit_vector = std.standard.bit_vector array (type 0 range <>) of type 1
-- CHECK-NEXT: unknown 0: an index range of constant none: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: an index range of constant none is open, and the value has no element that gives it (LRM 5.3.2.2) (in work.top(rtl))
-- CHECK-NEXT: unknown 1: the subtype of signal of_slice: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the subtype of signal of_slice is not evaluated (attribute) (in work.top(rtl))
-- CHECK-NEXT: unknown 2: the subtype of signal of_nothing: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the subtype of signal of_nothing is not evaluated (attribute) (in work.top(rtl))
-- CHECK-NEXT: unknown 3: the subtype of variable v: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the subtype of variable v is not evaluated (subprogram) (in work.top(rtl))
-- CHECK-NEXT: port d : in type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port k : in type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port q : out type 0, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: constant none : type 4 = () (1 to 0) at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal of_slice : unknown 1, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal of_nothing : unknown 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: process in block 0: assignment on d, k at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: q <= subprogram 0(d(k downto 0)) : type 0
-- CHECK-NEXT: subprogram 0: function work.top(rtl).width[std.standard.bit_vector return std.standard.integer] return type 0 in block 0 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: parameter x : constant in type 7 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: variable v : unknown 3 at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: return value v'length : type 5
-- CHECK-NEXT: not yet emitted: attributes (DS-5)
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: an index range of constant none is open, and the value has no element that gives it (LRM 5.3.2.2) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the subtype of variable v is not evaluated (subprogram) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the subtype of signal of_slice is not evaluated (attribute) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the subtype of signal of_nothing is not evaluated (attribute) (in work.top(rtl))
-- FILE: t.vhd
entity top is
  port (d : in bit_vector(7 downto 0); k : in natural; q : out natural);
end entity;
architecture rtl of top is
  type words is array (natural range <>) of bit_vector;
  constant none : words := words'(1 to 0 => "01");
  function width(x : bit_vector) return natural is
    variable v : x'subtype;
  begin
    return v'length;
  end function;
  signal of_slice : d(3 downto 0)'subtype;
  signal of_nothing : none'element;
begin
  q <= width(d(k downto 0));
end architecture;
