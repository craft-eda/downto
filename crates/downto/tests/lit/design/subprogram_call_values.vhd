-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 1 range 0 to 3) of type 0
-- CHECK-NEXT: type 4: std.standard.bit_vector array (type 1 range 4 downto 1) of type 0
-- CHECK-NEXT: type 5: work.top(rtl).words array (type 1 range 0 to 2) of type 4
-- CHECK-NEXT: type 6: std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 7: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 8: std.standard.bit_vector array (type 1 range 3 downto 0) of type 0
-- CHECK-NEXT: type 9: std.standard.bit_vector array (type 1 range 2 downto 0) of type 0
-- CHECK-NEXT: type 10: std.standard.bit_vector array (type 1 range 6 downto 1) of type 0
-- CHECK-NEXT: type 11: std.standard.bit_vector array (type 1 range k downto 1) of type 0
-- CHECK-NEXT: type 12: std.standard.bit_vector array (type 1 range 6 downto 0) of type 0
-- CHECK-NEXT: type 13: std.standard.bit_vector array (type 1 range 4 downto 0) of type 0
-- CHECK-NEXT: type 14: std.standard.bit_vector array (type 1 range n downto 0) of type 0
-- CHECK-NEXT: type 15: std.standard.bit_vector array (type 1 range 5 downto 0) of type 0
-- CHECK-NEXT: port i : in type 0, unresolved at
-- CHECK-NEXT: port sg : in type 1, unresolved at
-- CHECK-NEXT: port o : out type 2, unresolved at
-- CHECK-NEXT: constant lit : type 3 = "1000" (0 to 3) at
-- CHECK-NEXT: signal wide : type 5, unresolved at
-- CHECK-NEXT: process in block 0: process on i, sg, wide at
-- CHECK-NEXT: variable s : type 1 at
-- CHECK-NEXT: s := subprogram 0(i, lit) : type 1
-- CHECK-NEXT: s := (s + subprogram 2(i, 5)) : type 7
-- CHECK-NEXT: s := (s + subprogram 4(i, 6)) : type 7
-- CHECK-NEXT: s := (s + subprogram 6(i, sg)) : type 7
-- CHECK-NEXT: s := (s + subprogram 7(i, 3)) : type 7
-- CHECK-NEXT: s := (s + subprogram 8(i, "0101" (0 to 3))) : type 7
-- CHECK-NEXT: s := (s + subprogram 8(i, "1111" (0 to 3))) : type 7
-- CHECK-NEXT: s := (s + subprogram 9(wide)) : type 7
-- CHECK-NEXT: s := (s + subprogram 10(i, sg)) : type 7
-- CHECK-NEXT: s := (s + subprogram 11(i, 3)) : type 7
-- CHECK-NEXT: o <= s
-- CHECK-NEXT: subprogram 0: function work.top(rtl).own_range[std.standard.bit, std.standard.bit_vector return std.standard.integer] return type 1 in block 0 at
-- CHECK-NEXT: parameter u : constant in type 0 at
-- CHECK-NEXT: parameter x : constant in type 8 = "1000" (3 downto 0) at
-- CHECK-NEXT: variable v : type 9 at
-- CHECK-NEXT: v(0) := u
-- CHECK-NEXT: return value 3
-- CHECK-NEXT: subprogram 1: function work.top(rtl).g[std.standard.bit, std.standard.integer return std.standard.integer] return type 1 in block 0 at
-- CHECK-NEXT: parameter u : constant in type 0 at
-- CHECK-NEXT: parameter n : constant in type 1 = 5 at
-- CHECK-NEXT: variable v : type 15 at
-- CHECK-NEXT: v(0) := u
-- CHECK-NEXT: return value 6
-- CHECK-NEXT: subprogram 2: function work.top(rtl).named[std.standard.bit, std.standard.integer return std.standard.integer] return type 1 in block 0 at
-- CHECK-NEXT: parameter u : constant in type 0 at
-- CHECK-NEXT: parameter k : constant in type 1 = 5 at
-- CHECK-NEXT: return value subprogram 1(u, 5) : type 1
-- CHECK-NEXT: subprogram 3: function work.top(rtl).of_nested[std.standard.bit, std.standard.integer return std.standard.integer].inner[std.standard.bit return std.standard.integer] return type 1 in subprogram 4 at
-- CHECK-NEXT: parameter y : constant in type 0 at
-- CHECK-NEXT: variable z : type 10 at
-- CHECK-NEXT: z(1) := y
-- CHECK-NEXT: return value 6
-- CHECK-NEXT: subprogram 4: function work.top(rtl).of_nested[std.standard.bit, std.standard.integer return std.standard.integer] return type 1 in block 0 at
-- CHECK-NEXT: parameter u : constant in type 0 at
-- CHECK-NEXT: parameter k : constant in type 1 = 6 at
-- CHECK-NEXT: return value subprogram 3(u) : type 1
-- CHECK-NEXT: subprogram 5: function work.top(rtl).of_nested[std.standard.bit, std.standard.integer return std.standard.integer].inner[std.standard.bit return std.standard.integer] return type 1 in subprogram 6 at
-- CHECK-NEXT: parameter y : constant in type 0 at
-- CHECK-NEXT: variable z : type 11 at
-- CHECK-NEXT: z(1) := y
-- CHECK-NEXT: return value z'length : type 7
-- CHECK-NEXT: subprogram 6: function work.top(rtl).of_nested[std.standard.bit, std.standard.integer return std.standard.integer] return type 1 in block 0 at
-- CHECK-NEXT: parameter u : constant in type 0 at
-- CHECK-NEXT: parameter k : constant in type 1 at
-- CHECK-NEXT: return value subprogram 5(u) : type 1
-- CHECK-NEXT: subprogram 7: function work.top(rtl).of_constant[std.standard.bit, std.standard.integer return std.standard.integer] return type 1 in block 0 at
-- CHECK-NEXT: parameter u : constant in type 0 at
-- CHECK-NEXT: parameter n : constant in type 1 = 3 at
-- CHECK-NEXT: constant c : type 1 = 6 at
-- CHECK-NEXT: variable v : type 12 at
-- CHECK-NEXT: v(0) := u
-- CHECK-NEXT: return value 7
-- CHECK-NEXT: subprogram 8: function work.top(rtl).of_length[std.standard.bit, std.standard.bit_vector return std.standard.integer] return type 1 in block 0 at
-- CHECK-NEXT: parameter u : constant in type 0 at
-- CHECK-NEXT: parameter x : constant in type 3 at
-- CHECK-NEXT: variable v : type 13 at
-- CHECK-NEXT: v(0) := u
-- CHECK-NEXT: return value 5
-- CHECK-NEXT: subprogram 9: function work.top(rtl).of_elements[work.top(rtl).words return std.standard.integer] return type 1 in block 0 at
-- CHECK-NEXT: parameter x : constant in type 5 at
-- CHECK-NEXT: return value 7
-- CHECK-NEXT: subprogram 10: function work.top(rtl).scaled[std.standard.bit, std.standard.integer return std.standard.integer] return type 1 in block 0 at
-- CHECK-NEXT: parameter u : constant in type 0 at
-- CHECK-NEXT: parameter n : constant in type 1 at
-- CHECK-NEXT: variable v : type 14 at
-- CHECK-NEXT: v(0) := u
-- CHECK-NEXT: return value ((n * 4) + 1) : type 7
-- CHECK-NEXT: subprogram 11: function work.top(rtl).scaled[std.standard.bit, std.standard.integer return std.standard.integer] return type 1 in block 0 at
-- CHECK-NEXT: parameter u : constant in type 0 at
-- CHECK-NEXT: parameter n : constant in type 1 = 3 at
-- CHECK-NEXT: variable v : type 8 at
-- CHECK-NEXT: v(0) := u
-- CHECK-NEXT: return value 13

-- FILE: t.vhd
entity top is
  port (i : in bit; sg : in natural; o : out integer);
end entity;
architecture rtl of top is
  type words is array (natural range <>) of bit_vector;
  constant lit : bit_vector(0 to 3) := "1000";
  signal wide : words(0 to 2)(4 downto 1);
  function own_range(u : bit; x : bit_vector(3 downto 0)) return natural is
    variable v : bit_vector(bit'pos(x(3)) + 1 downto 0);
  begin
    v(0) := u;
    return v'length;
  end function;
  function g(u : bit; n : natural) return natural is
    variable v : bit_vector(n downto 0);
  begin
    v(0) := u;
    return v'length;
  end function;
  function named(u : bit; k : natural) return natural is
  begin
    return g(n => k, u => u);
  end function;
  function of_nested(u : bit; k : natural) return natural is
    function inner(y : bit) return natural is
      variable z : bit_vector(k downto 1);
    begin
      z(1) := y;
      return z'length;
    end function;
  begin
    return inner(u);
  end function;
  function of_constant(u : bit; n : natural) return natural is
    constant c : natural := n * 2;
    variable v : bit_vector(c downto 0);
  begin
    v(0) := u;
    return v'length;
  end function;
  function of_length(u : bit; x : bit_vector) return natural is
    variable v : bit_vector(x'length downto 0);
  begin
    v(0) := u;
    return v'length;
  end function;
  function scaled(u : bit; n : natural) return natural is
    variable v : bit_vector(n downto 0);
  begin
    v(0) := u;
    return n * 4 + 1;
  end function;
  function of_elements(x : words) return natural is
  begin
    return x'length + x(0)'length;
  end function;
begin
  process (all)
    variable s : natural;
  begin
    s := own_range(i, lit);
    s := s + named(i, 5);
    s := s + of_nested(i, 6);
    s := s + of_nested(i, sg);
    s := s + of_constant(i, 3);
    s := s + of_length(i, "0101");
    s := s + of_length(i, "1111");
    s := s + of_elements(wide);
    s := s + scaled(i, sg);
    s := s + scaled(i, 3);
    o <= s;
  end process;
end architecture;
