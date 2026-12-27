-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 7 downto 0) of type 1
-- CHECK-NEXT: type 3: std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 4: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 5: s = std.standard.bit_vector array (type 0 range s'left downto 0) of type 1
-- CHECK-NEXT: type 6: std.standard.bit_vector array (type 0 range a'left downto 0) of type 1
-- CHECK-NEXT: type 7: std.standard.bit_vector array (type 0 range of_signal'left downto 0) of type 1
-- CHECK-NEXT: type 8: std.standard.bit_vector array (type 0 range of_call'left to c) of type 1
-- CHECK-NEXT: type 9: std.standard.bit_vector array (type 0 range (of_signal'length - 1) downto 0) of type 1
-- CHECK-NEXT: type 10: std.standard.bit_vector array (type 0 range of_signal'range(1)) of type 1
-- CHECK-NEXT: type 11: bit_vector = std.standard.bit_vector array (type 0 range <>) of type 1
-- CHECK-NEXT: type 12: std.standard.bit_vector array (type 0 range of_result'range'range(1)) of type 1
-- CHECK-NEXT: type 13: std.standard.bit_vector array (type 0 range of_field.f'left downto c) of type 1
-- CHECK-NEXT: type 14: work.top(rtl).q[std.standard.integer, std.standard.integer].pair record (f : type 13; g : type 0)
-- CHECK-NEXT: type 15: work.top(rtl).q[std.standard.integer, std.standard.integer].matrix array (type 0 range 0 to of_dimensions'right(1), type 0 range c downto of_dimensions'right(2)) of type 1
-- CHECK-NEXT: type 16: std.standard.bit_vector array (type 0 range of_elements'element'left downto 0) of type 1
-- CHECK-NEXT: type 17: work.top(rtl).q[std.standard.integer, std.standard.integer].words array (type 0 range 0 to c) of type 16
-- CHECK-NEXT: type 18: std.standard.bit_vector array (type 0 range of_constants'left downto 1) of type 1
-- CHECK-NEXT: type 19: std.standard.integer range 0 to of_scalar'right
-- CHECK-NEXT: type 20: std.standard.bit_vector array (type 0 range y'left downto 0) of type 1
-- CHECK-NEXT: type 21: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 22: std.standard.bit_vector array (type 0 range <>) of type 1
-- CHECK-NEXT: type 23: std.standard.bit_vector array (type 0 range n downto 1) of type 1
-- CHECK-NEXT: port v : in type 2, unresolved at
-- CHECK-NEXT: port sg : in type 0, unresolved at
-- CHECK-NEXT: port o : out type 1, unresolved at
-- CHECK-NEXT: port l : out type 0, unresolved at
-- CHECK-NEXT: process in block 0: process on list v, sg at
-- CHECK-NEXT: variable n : type 0 at
-- CHECK-NEXT: variable k : type 0 at
-- CHECK-NEXT: variable r : type 1 at
-- CHECK-NEXT: n := 8
-- CHECK-NEXT: call subprogram 1(n, v, r, k)
-- CHECK-NEXT: o <= r
-- CHECK-NEXT: l <= k
-- CHECK-NEXT: call subprogram 5(n, k)
-- CHECK-NEXT: subprogram 0: function work.top(rtl).p[std.standard.integer, std.standard.bit_vector, std.standard.bit, std.standard.integer].inner[std.standard.bit return std.standard.integer] return type 0 in subprogram 1 at
-- CHECK-NEXT: parameter q : constant in type 1 at
-- CHECK-NEXT: variable w : type 5 at
-- CHECK-NEXT: w(0) := q
-- CHECK-NEXT: return value w'length : type 4
-- CHECK-NEXT: subprogram 1: procedure work.top(rtl).p[std.standard.integer, std.standard.bit_vector, std.standard.bit, std.standard.integer] in block 0 at
-- CHECK-NEXT: parameter n : variable inout type 0 at
-- CHECK-NEXT: parameter x : constant in type 2 at
-- CHECK-NEXT: parameter r : variable out type 1 at
-- CHECK-NEXT: parameter k : variable out type 0 at
-- CHECK-NEXT: bound s'left : type 4 = (n - 1) at
-- CHECK-NEXT: bound a'left : type 4 = (n - 1) at
-- CHECK-NEXT: n := 4
-- CHECK-NEXT: r := x as type 6(0)
-- CHECK-NEXT: k := ((x as type 6'length * 100) + subprogram 0(x(0))) : type 4
-- CHECK-NEXT: subprogram 2: impure function work.top(rtl).level[return std.standard.integer] return type 0 in block 0 at
-- CHECK-NEXT: return value sg
-- CHECK-NEXT: subprogram 3: function work.top(rtl).zeros[std.standard.integer return std.standard.bit_vector] return type 11 in block 0 at
-- CHECK-NEXT: parameter n : constant in type 0 at
-- CHECK-NEXT: constant r : type 23 = (others => '0') at
-- CHECK-NEXT: return value r
-- CHECK-NEXT: subprogram 4: procedure work.top(rtl).q[std.standard.integer, std.standard.integer].z[std.standard.bit_vector] in subprogram 5 at
-- CHECK-NEXT: parameter y : constant in type 20 at
-- CHECK-NEXT: bound y'left : type 0 = n at
-- CHECK-NEXT: n := y'length : type 4
-- CHECK-NEXT: subprogram 5: procedure work.top(rtl).q[std.standard.integer, std.standard.integer] in block 0 at
-- CHECK-NEXT: parameter n : variable inout type 0 at
-- CHECK-NEXT: parameter c : constant in type 0 at
-- CHECK-NEXT: bound of_signal'left : type 0 = sg at
-- CHECK-NEXT: variable of_signal : type 7 at
-- CHECK-NEXT: bound of_call'left : type 0 = subprogram 2() at
-- CHECK-NEXT: variable of_call : type 8 at
-- CHECK-NEXT: variable of_object : type 9 at
-- CHECK-NEXT: variable of_range : type 10 at
-- CHECK-NEXT: bound of_result'range : type 11 = subprogram 3(n) at
-- CHECK-NEXT: variable of_result : type 12 at
-- CHECK-NEXT: bound of_field.f'left : type 0 = n at
-- CHECK-NEXT: variable of_field : type 14 at
-- CHECK-NEXT: bound of_dimensions'right(1) : type 0 = n at
-- CHECK-NEXT: bound of_dimensions'right(2) : type 0 = n at
-- CHECK-NEXT: variable of_dimensions : type 15 at
-- CHECK-NEXT: bound of_elements'element'left : type 0 = n at
-- CHECK-NEXT: variable of_elements : type 17 at
-- CHECK-NEXT: bound of_constants'left : type 4 = maximum(c, 2) at
-- CHECK-NEXT: variable of_constants : type 18 at
-- CHECK-NEXT: bound of_scalar'right : type 0 = n at
-- CHECK-NEXT: variable of_scalar : type 19 at
-- CHECK-NEXT: n := 3
-- CHECK-NEXT: of_scalar := of_object'length : type 4
-- CHECK-NEXT: call subprogram 4(of_signal)

-- FILE: t.vhd
entity top is
  port (v : in bit_vector(7 downto 0); sg : in natural; o : out bit; l : out natural);
end entity;
architecture rtl of top is
  procedure p(n : inout natural; x : in bit_vector(7 downto 0); r : out bit; k : out natural) is
    subtype s is bit_vector(n - 1 downto 0);
    alias a : bit_vector(n - 1 downto 0) is x;
    function inner(q : bit) return natural is
      variable w : s;
    begin
      w(0) := q;
      return w'length;
    end function;
  begin
    n := 4;
    r := a(0);
    k := a'length * 100 + inner(x(0));
  end procedure;
  impure function level return natural is
  begin
    return sg;
  end function;
  function zeros(n : natural) return bit_vector is
    constant r : bit_vector(n downto 1) := (others => '0');
  begin
    return r;
  end function;
  procedure q(n : inout natural; c : in natural) is
    type pair is record f : bit_vector; g : natural; end record;
    type matrix is array (natural range <>, natural range <>) of bit;
    type words is array (natural range <>) of bit_vector;
    variable of_signal : bit_vector(sg downto 0);
    variable of_call : bit_vector(level to c);
    variable of_object : bit_vector(of_signal'length - 1 downto 0);
    variable of_range : bit_vector(of_signal'range);
    variable of_result : bit_vector(zeros(n)'range);
    variable of_field : pair(f(n downto c));
    variable of_dimensions : matrix(0 to n, c downto n);
    variable of_elements : words(0 to c)(n downto 0);
    variable of_constants : bit_vector(maximum(c, 2) downto 1);
    variable of_scalar : natural range 0 to n;
    procedure z(y : bit_vector(n downto 0)) is
    begin
      n := y'length;
    end procedure;
  begin
    n := 3;
    of_scalar := of_object'length;
    z(of_signal);
  end procedure;
begin
  process (v, sg)
    variable n, k : natural;
    variable r : bit;
  begin
    n := 8;
    p(n, v, r, k);
    o <= r;
    l <= k;
    q(n, k);
  end process;
end architecture;
