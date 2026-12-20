package hexchar is
  function nibble(c : character) return natural;
end package hexchar;

package body hexchar is
  function nibble(c : character) return natural is
  begin
    case c is
      when '0' to '9' => return character'pos(c) - character'pos('0');
      when 'a' to 'f' => return character'pos(c) - character'pos('a') + 10;
      when 'A' to 'F' => return character'pos(c) - character'pos('A') + 10;
      when 'x' | 'b'  => return 0;
      when others     => return 0;
    end case;
  end function;
end package body hexchar;

use work.hexchar.all;

entity id_reg is
  generic (ID : string := "c3");
end entity id_reg;

architecture rtl of id_reg is
  constant VALUE : natural := 16 * nibble(ID(1)) + nibble(ID(2));
begin
end architecture rtl;
