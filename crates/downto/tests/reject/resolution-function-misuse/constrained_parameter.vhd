package vote_pkg is
  type vote_array is array (natural range <>) of bit;
  function majority(votes : vote_array(0 to 2)) return bit;
  subtype voted_bit is majority bit;
end package vote_pkg;

package body vote_pkg is
  function majority(votes : vote_array) return bit is
    variable ones : natural := 0;
  begin
    for i in votes'range loop
      if votes(i) = '1' then
        ones := ones + 1;
      end if;
    end loop;
    if 2 * ones > votes'length then
      return '1';
    end if;
    return '0';
  end function;
end package body vote_pkg;

use work.vote_pkg.all;

entity tmr_flag is
  port (copy0, copy1, copy2 : in bit; flag : out bit);
end entity tmr_flag;

architecture rtl of tmr_flag is
  signal voted : voted_bit;
begin
  voted <= copy0;
  voted <= copy1;
  voted <= copy2;
  flag <= voted;
end architecture rtl;
