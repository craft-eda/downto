-- An error in what stops evaluation is the reason, also where the same
-- without the error would stop it: in the name of an attribute or its prefix,
-- a range that is not complete, a bound of another type, an external name, an
-- alias, and the declaration of a function without a body. The value of a
-- signal and the prefix of a user-defined attribute are not read, so their
-- errors explain nothing: own_attribute and own_object have a DT0600 (DS-12,
-- LRM 4.2, 5.2.1, 7.2, 8.6, 8.7).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK: unit 0: work.top(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 1 range 3 downto 0) of type 2
-- CHECK-NEXT: unknown 0: the subtype of port p: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch1 is not declared
-- CHECK-NEXT: unknown 1: the subtype of port q: error, DT0330 at t.vhd:{{[0-9.]+}}: attribute 'range needs an array prefix, not an object of scalar integer type integer
-- CHECK-NEXT: unknown 2: the subtype of port r: error, DT0101 at t.vhd:{{[0-9.]+}}: expected 'to' or 'downto'
-- CHECK-NEXT: unknown 3: the initial value of signal v: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch2 is not declared
-- CHECK-NEXT: unknown 4: the initial value of signal y: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch3 is not declared
-- CHECK-NEXT: unknown 5: the subtype of signal range_of_nothing: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch4 is not declared
-- CHECK-NEXT: unknown 6: the subtype of signal range_of_a_scalar: error, DT0330 at t.vhd:{{[0-9.]+}}: attribute 'range needs an array prefix, not an object of scalar integer type integer
-- CHECK-NEXT: unknown 7: the subtype of signal no_direction: error, DT0101 at t.vhd:{{[0-9.]+}}: expected 'to' or 'downto'
-- CHECK-NEXT: unknown 8: the subtype of signal subtype_of_nothing: error, DT0206 at t.vhd:{{[0-9.]+}}: nosuch5 is not declared
-- CHECK-NEXT: unknown 9: the subtype of signal element_of_a_scalar: error, DT0330 at t.vhd:{{[0-9.]+}}: the prefix of 'element must be an array, not integer type integer
-- CHECK-NEXT: unknown 10: the value of constant of_no_body: error, DT0220 at t.vhd:{{[0-9.]+}}: function no_body has no body
-- CHECK-NEXT: unknown 11: the subtype of signal bound_of_another_type: error, DT0308 at t.vhd:{{[0-9.]+}}: a discrete range must be of a discrete type, not array
-- CHECK-NEXT: unknown 12: the value of constant external: error, DT0461 at t.vhd:{{[0-9.]+}}: :top declares no object nosuch6 (LRM 8.7) (in instance :top)
-- CHECK-NEXT: unknown 13: the value of constant of_an_alias: error, DT0461 at t.vhd:{{[0-9.]+}}: :top declares no object nosuch7 (LRM 8.7) (in instance :top)
-- CHECK-NEXT: unknown 14: the value of constant own_attribute: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of constant own_attribute is not evaluated (attribute) (in work.top(a))
-- CHECK-NEXT: unknown 15: the value of constant own_object: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of constant own_object is not evaluated (object) (in work.top(a))
-- CHECK-NEXT: generic n : type 0 = 3 at
-- CHECK-NEXT: port x : in type 0, unresolved at
-- CHECK-NEXT: port p : in unknown 0, unresolved at
-- CHECK-NEXT: port q : in unknown 1, unresolved at
-- CHECK-NEXT: port r : in unknown 2, unresolved at
-- CHECK-NEXT: constant k6 : type 0 = 6 at
-- CHECK-NEXT: signal v : type 3, unresolved = unknown 3 at
-- CHECK-NEXT: signal y : type 0, unresolved = unknown 4 at
-- CHECK-NEXT: signal range_of_nothing : unknown 5, unresolved at
-- CHECK-NEXT: signal range_of_a_scalar : unknown 6, unresolved at
-- CHECK-NEXT: signal no_direction : unknown 7, unresolved at
-- CHECK-NEXT: signal subtype_of_nothing : unknown 8, resolution unknown 8 at
-- CHECK-NEXT: signal element_of_a_scalar : unknown 9, resolution unknown 9 at
-- CHECK-NEXT: constant of_no_body : type 0 = unknown 10 at
-- CHECK-NEXT: signal bound_of_another_type : unknown 11, unresolved at
-- CHECK-NEXT: constant external of work.top(a).lp : type 0 = unknown 12 at
-- CHECK-NEXT: constant of_an_alias : type 0 = unknown 13 at
-- CHECK-NEXT: constant own_attribute : type 0 = unknown 14 at
-- CHECK-NEXT: constant own_object : type 0 = unknown 15 at
-- FILE: t.vhd
entity top is
  generic (n : integer := 3);
  port (
    x : in integer;
    p : in bit_vector(nosuch1'range);
    q : in bit_vector(x'range);
    r : in integer range 0 3);
end entity;
architecture a of top is
  constant k6 : integer := 6;
  signal v : bit_vector(3 downto 0) := nosuch2'path_name;
  signal y : integer := nosuch3'length;
  attribute level : integer;
  attribute level of v : signal is 7;
  signal range_of_nothing : bit_vector(nosuch4'range);
  signal range_of_a_scalar : bit_vector(y'range);
  signal no_direction : integer range 0 7;
  signal subtype_of_nothing : nosuch5'subtype;
  signal element_of_a_scalar : y'element;
  function no_body return integer;
  constant of_no_body : integer := no_body;
  type t is array (1 to v) of bit;
  signal bound_of_another_type : t;
  package lp is
    constant external : integer := << constant .top.nosuch6 : integer >>;
  end package;
  alias other is << constant .top.nosuch7 : integer >>;
  constant of_an_alias : integer := other;
  constant own_attribute : integer := v'level;
  constant own_object : integer := y;
begin
end architecture;
