-- The type of an alias of a slice is that of the slice, whose index range
-- is the discrete range as written (LRM 8.5): it is printed on the base
-- type of the array, as is that of a slice of a slice, of an alias and of
-- an array type with a constraint of its own. The constraint the object
-- gives the elements, which the base type lacks (LRM 5.3.2.1), is shown as
-- _.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK:   alias work.e(a).a1 : object work.e(a).mem'base(0 to 3)(_)
-- CHECK-NEXT:   alias work.e(a).a2 : object work.e(a).mem'base(1 to 2)(_)
-- CHECK-NEXT:   alias work.e(a).a3 : object work.e(a).vec(3 downto 0)
-- CHECK-NEXT:   alias work.e(a).a4 : object std.standard.bit_vector(b'high downto 4)
-- CHECK-NEXT:   alias work.e(a).a5 : object std.standard.bit_vector(_)
-- CHECK-NEXT:   alias work.e(a).a6 : object std.standard.bit_vector(1 downto 0)
-- CHECK-NEXT:   alias work.e(a).a7 : object work.e(a).open_mem(0 to 1)(_)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end entity;
architecture a of e is
  type mem is array (0 to 7) of bit_vector(3 downto 0);
  type vec is array (natural range <>) of bit;
  type open_mem is array (natural range <>) of bit_vector;
  signal m : mem;
  signal o : open_mem(0 to 3)(1 downto 0);
  signal v : vec(7 downto 0);
  signal b : bit_vector(7 downto 0);
  alias a1 is m(0 to 3);
  alias a2 is a1(1 to 2);
  alias a3 is v(3 downto 0);
  alias a4 is b(b'high downto 4);
  alias a5 is m(1);
  alias a6 is a5(1 downto 0);
  alias a7 is o(0 to 1);
begin
end architecture;
