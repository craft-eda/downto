library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity decimator is
  port (
    clk     : in  std_ulogic;
    valid   : in  std_ulogic;
    sample  : in  signed(15 downto 0);
    out_vld : out std_ulogic;
    result  : out signed(15 downto 0)
  );
end entity decimator;

architecture rtl of decimator is
  constant FACTOR : positive := dsp.filter_spec.DECIMATION;
  signal phase    : natural range 0 to FACTOR - 1 := 0;
begin
  process (clk) is
  begin
    if rising_edge(clk) then
      out_vld <= '0';
      if valid = '1' then
        if phase = FACTOR - 1 then
          phase   <= 0;
          result  <= sample;
          out_vld <= '1';
        else
          phase <= phase + 1;
        end if;
      end if;
    end if;
  end process;
end architecture rtl;
