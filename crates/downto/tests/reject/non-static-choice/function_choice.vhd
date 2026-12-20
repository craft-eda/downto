package widths is
  function bytes(bits : natural) return natural;
end package widths;

package body widths is
  function bytes(bits : natural) return natural is
  begin
    return (bits + 7) / 8;
  end function;
end package body widths;

use work.widths.all;

entity len_check is
  port (
    len   : in  natural range 0 to 64;
    valid : out bit
  );
end entity len_check;

architecture rtl of len_check is
begin
  check : process (len) is
  begin
    case len is
      when bytes(32) => valid <= '1';
      when 8         => valid <= '1';
      when others    => valid <= '0';
    end case;
  end process check;
end architecture rtl;
