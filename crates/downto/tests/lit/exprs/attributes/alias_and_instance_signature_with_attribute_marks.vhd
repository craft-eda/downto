-- The signature of an alias and that of a subprogram instantiation are signatures as any
-- other (LRM 4.4, 4.5.3, 6.6.3), so 'SUBTYPE and 'ELEMENT of a prefix are type marks in
-- them (LRM 6.3, 16.2.2, 16.2.3). A generic type that the header maps denotes its actual
-- in each signature (LRM 4.7, 6.5.3).
-- diag_alias_and_instance_signature_with_attribute_marks.vhd is the twin.
-- RUN: downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- FILE: t.vhd
package header is
  generic (type t);
  generic map (t => bit);
  procedure p(v : in bit);
  attribute note : string;
  attribute note of p [t] : procedure is "p";
  alias q is p [t];
end package;
entity top is
end entity;
architecture rtl of top is
  type words is array (natural range <>) of bit_vector(1 downto 0);
  signal a : bit;
  signal w : words(0 to 1);
  procedure look(x : bit) is begin end procedure;
  procedure look(x : bit_vector) is begin end procedure;
  function f(x : bit) return bit_vector is begin return (x, x); end function;
  procedure g generic (type t) parameter (x : bit) is begin end procedure;
  procedure g generic (type t) parameter (x : integer) is begin end procedure;
  alias of_object is look [a'subtype];
  alias of_element is look [w'element];
  alias of_nested is look [words'element'element];
  alias of_function is f [w(0)(1)'subtype return w'element];
  alias of_call is look [f('1')'subtype];
  procedure of_instance is new g [a'subtype] generic map (t => bit);
begin
  process
  begin
    of_object('1');
    of_element("10");
    of_nested('1');
    of_element(of_function('1'));
    of_instance('1');
    wait;
  end process;
end architecture;
