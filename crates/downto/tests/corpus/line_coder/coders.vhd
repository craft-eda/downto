library ieee;
use ieee.std_logic_1164.all;

package line_pkg is
  type line_code is (NRZ, NRZI, MANCHESTER, AMI);
  function symbols_per_bit(code : line_code) return positive;
end package line_pkg;

package body line_pkg is
  function symbols_per_bit(code : line_code) return positive is
  begin
    case code is
      when MANCHESTER => return 2;
      when others     => return 1;
    end case;
  end function;
end package body line_pkg;

library ieee;
use ieee.std_logic_1164.all;

-- Level encoder: NRZ passes data, NRZI toggles on ones.
entity level_enc is
  port (clk, rst, bit_in : in std_ulogic; tx : out std_ulogic_vector(1 downto 0));
end entity level_enc;

architecture nrz of level_enc is
begin
  tx <= '0' & bit_in when rising_edge(clk);
end architecture nrz;

architecture nrzi of level_enc is
  signal level : std_ulogic := '0';
begin
  process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        level <= '0';
      elsif bit_in = '1' then
        level <= not level;
      end if;
    end if;
  end process;
  tx <= '0' & level;
end architecture nrzi;

library ieee;
use ieee.std_logic_1164.all;

-- Two half-bit symbols per data bit.
entity manchester_enc is
  generic (IEEE_802_3 : boolean := true);
  port (clk, rst, bit_in : in std_ulogic; tx : out std_ulogic_vector(1 downto 0));
end entity manchester_enc;

architecture rtl of manchester_enc is
begin
  process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        tx <= "00";
      elsif IEEE_802_3 then
        tx <= (not bit_in) & bit_in;
      else
        tx <= bit_in & (not bit_in);
      end if;
    end if;
  end process;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

-- Alternate mark inversion: tx(1) is the sign, tx(0) the mark.
entity ami_enc is
  port (clk, rst, bit_in : in std_ulogic; tx : out std_ulogic_vector(1 downto 0));
end entity ami_enc;

architecture rtl of ami_enc is
  signal polarity : std_ulogic := '0';
begin
  process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        polarity <= '0';
        tx       <= "00";
      elsif bit_in = '1' then
        polarity <= not polarity;
        tx       <= polarity & '1';
      else
        tx <= "00";
      end if;
    end if;
  end process;
end architecture rtl;
