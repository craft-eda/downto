library ieee;
use ieee.std_logic_1164.all;
use work.cdc_attrs_pkg.all;

entity cdc_checker is
  generic (
    SETUP : time := 1 ns;
    HOLD  : time := 500 ps
  );
  port (
    clk  : in std_ulogic;
    data : in std_ulogic_vector
  );
  attribute owner of cdc_checker : entity is "verification";
end entity cdc_checker;

architecture behavioral of cdc_checker is
  signal clk_late : std_ulogic;
  signal violations : natural := 0;
begin
  clk_late <= clk'delayed(HOLD);

  setup_check : process (clk) is
  begin
    if clk'event and clk = '1' and clk'last_value = '0' then
      if not data'stable(SETUP) then
        report cdc_checker'instance_name & " setup violation, data changed " &
               time'image(data'last_event) & " before edge"
          severity warning;
      end if;
    end if;
  end process setup_check;

  hold_check : process (clk_late) is
  begin
    if rising_edge(clk_late) and data'last_event < HOLD then
      report hold_check'simple_name & ": hold violation on " & data'path_name severity warning;
    end if;
  end process hold_check;

  activity : process (data'transaction) is
    variable seen : natural := 0;
  begin
    seen := seen + 1;
    if data'quiet(10 * SETUP) and seen > 1 then
      report "first activity after a long quiet period" severity note;
    end if;
  end process activity;
end architecture behavioral;
