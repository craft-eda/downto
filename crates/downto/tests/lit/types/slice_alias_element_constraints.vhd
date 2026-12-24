-- An alias of a slice is shown with what the object gives its elements,
-- whatever the name of the object: a record element, whose subtype a
-- record constraint can constrain (LRM 5.3.3), an array element (LRM 8.4),
-- an alias in this unit, in another or seen through a package instance (LRM
-- 6.6.2), and elements whose subtype is a named one, of an array of
-- arrays or of a record type. An element without a constraint shows none.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK:   alias work.e(a).of_record : object work.p.open_mem(0 to 1)(_)
-- CHECK:   alias work.e(a).of_element : object work.p.open_mem(0 to 1)(_)
-- CHECK:   alias work.e(a).of_matrix : object work.e(a).matrix(0 to 0)(_)(_)
-- CHECK:   alias work.e(a).of_far : object work.p.open_mem(0 to 1)(_)
-- CHECK:   alias work.e(a).of_far_name : object work.p.open_mem(0 to 1)(_)
-- CHECK:   alias work.e(a).of_whole : object work.p.open_mem(0 to 1)(_)
-- CHECK:   alias work.e(a).of_words : object work.e(a).words'base(0 to 1)(_)
-- CHECK:   alias work.e(a).of_fixeds : object work.e(a).fixeds'base(0 to 1)(_)
-- CHECK:   alias work.e(a).of_pairs : object work.e(a).pairs'base(0 to 1)(w(_))
-- CHECK:   alias work.e(a).of_like : object work.p.open_mem(0 to 1)(_)
-- CHECK:   alias work.e(a).by_type : object work.p.open_mem(natural range 0 to 1)(_)
-- CHECK:   alias work.e(a).of_bits : object work.e(a).bits(0 to 1)
-- CHECK-NOT: (_)
-- CHECK:   alias work.e(a).of_bit_pairs : object work.e(a).bit_pairs(0 to 1)
-- CHECK-NOT: (_)
-- CHECK:   alias work.e(a).of_instance : object work.i.arr'base(0 to 1)(_)
-- CHECK:   alias work.g.far : object work.g.arr(0 to 2)
-- CHECK-NOT: (_)
-- CHECK:   alias work.p.far : object work.p.open_mem(0 to 2)(_)
-- CHECK:   alias work.p.whole : object work.p.open_mem(_)(_)
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
  type open_mem is array (natural range <>) of bit_vector;
  signal s : open_mem(0 to 3)(1 downto 0);
  alias far is s(0 to 2);
  alias whole is s;
end package;
package g is
  generic (type t);
  type arr is array (natural range <>) of t;
  signal s : arr(0 to 3);
  alias far is s(0 to 2);
end package;
package i is new work.g generic map (t => bit_vector(1 downto 0));
use work.p.all;
entity e is
end entity;
architecture a of e is
  subtype word is bit_vector(3 downto 0);
  type rec is record
    f : open_mem;
    n : integer;
  end record;
  type matrix is array (natural range <>) of open_mem;
  type words is array (natural range <>) of word;
  type fixed is array (0 to 1) of bit;
  type fixeds is array (natural range <>) of fixed;
  type pair is record
    w : word;
    b : bit;
  end record;
  type pairs is array (natural range <>) of pair;
  type bits is array (natural range <>) of bit;
  type bit_pair is record
    a, b : bit;
  end record;
  type bit_pairs is array (natural range <>) of bit_pair;
  signal r : rec(f(0 to 3)(1 downto 0));
  signal m : matrix(0 to 1)(0 to 3)(1 downto 0);
  signal w : words(0 to 3);
  signal c : fixeds(0 to 3);
  signal q : pairs(0 to 3);
  signal b : bits(0 to 3);
  signal d : bit_pairs(0 to 3);
  signal like : r.f'subtype;
  alias of_record is r.f(0 to 1);
  alias of_element is m(1)(0 to 1);
  alias of_matrix is m(0 to 0);
  alias of_far is far(0 to 1);
  alias of_far_name is work.p.far(0 to 1);
  alias of_whole is whole(0 to 1);
  alias of_words is w(0 to 1);
  alias of_fixeds is c(0 to 1);
  alias of_pairs is q(0 to 1);
  alias of_like is like(0 to 1);
  alias by_type is r.f(natural range 0 to 1);
  alias of_bits is b(0 to 1);
  alias of_bit_pairs is d(0 to 1);
  alias of_instance is work.i.far(0 to 1);
begin
end architecture;
