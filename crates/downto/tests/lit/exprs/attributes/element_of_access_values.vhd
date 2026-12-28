-- An access value as the prefix of 'ELEMENT stands for the array it designates (LRM 8.1,
-- 16.2.3), as a variable, a part of one or the result of a call, in a subtype indication,
-- a signature and before another attribute. diag_element_of_access_values.vhd is the twin.
-- RUN: downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
begin
  process
    type words is array (natural range <>) of bit_vector(1 downto 0);
    type words_ptr is access words;
    type ptrs is array (0 to 1) of words_ptr;
    variable v : words_ptr := new words(0 to 1);
    variable a : ptrs;
    impure function call return words_ptr is begin return v; end function;
    variable x : v'element := "10";
    variable y : a(0)'element := "10";
    variable z : v'element'element := '1';
    variable c : call'element := "10";
    procedure p(x : bit_vector) is begin end procedure;
    procedure p(x : bit) is begin end procedure;
    attribute note : string;
    attribute note of p [v'element] : procedure is "p";
    alias q is p [v'element'element];
  begin
    x := y and v(0);
    q(z);
    for i in v'element'range loop
      x(i) := z;
    end loop;
    wait;
  end process;
end architecture;
