-- 'ELEMENT of an array object, or of an alias of one, denotes a fully
-- constrained subtype, so 'ELEMENT of that subtype is constrained again
-- at every depth; 'ELEMENT of an array subtype denotes the element subtype
-- that the subtype's element constraint gives (LRM 16.2.3, 5.3.2.2). Each
-- of these is a prefix of 'LENGTH (LRM 16.2.3).
-- RUN: downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: s'element'element'length : std.standard.integer (from universal_integer) attribute length
-- CHECK: c3'element'element'length : std.standard.integer (from universal_integer) attribute length
-- CHECK: al'element'element'length : std.standard.integer (from universal_integer) attribute length
-- CHECK: x'element'element'length : std.standard.integer (from universal_integer) attribute length
-- CHECK: x1'element'length : std.standard.integer (from universal_integer) attribute length
-- CHECK: x5'element'length : std.standard.integer (from universal_integer) attribute length
-- CHECK: e1'length : std.standard.integer (from universal_integer) attribute length
-- CHECK: e2'length : std.standard.integer (from universal_integer) attribute length
-- CHECK: e3'length : std.standard.integer (from universal_integer) attribute length
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type u2 is array (natural range <>) of bit_vector;
  type u3 is array (natural range <>) of u2;
  signal s : u3(0 to 0)(0 to 0)(3 downto 0);
  constant c3 : u3 := (0 => (0 => x"12"));
  alias al : u3 is s;
  subtype x is u3(0 to 0)(0 to 0)(3 downto 0);
  subtype x1 is u2(0 to 0)(3 downto 0);
  subtype x5 is u2(open)(3 downto 0);
  subtype e1 is x1'element;
  subtype e2 is s'element;
  subtype e3 is x'element;
  constant k1 : integer := s'element'element'length;
  constant k2 : integer := c3'element'element'length;
  constant k3 : integer := al'element'element'length;
  constant k4 : integer := x'element'element'length;
  constant k5 : integer := x1'element'length;
  constant k6 : integer := x5'element'length;
  constant k7 : integer := e1'length + e2'length + e3'length;
end package;
