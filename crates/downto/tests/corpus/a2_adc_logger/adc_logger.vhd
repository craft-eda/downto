library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.adc_pkg.all;

entity adc_logger is
  generic (
    CHANNELS : positive range 1 to 99 := 4;
    BITS     : positive range 8 to 16 := 12;
    VREF_STR : string := "3300 mV";
    LIMIT    : string := "85.0"
  );
  port (
    clk     : in  std_ulogic;
    rst     : in  std_ulogic;
    valid   : in  std_ulogic;
    channel : in  natural range 0 to CHANNELS - 1;
    code    : in  unsigned(BITS - 1 downto 0);
    alarm   : out std_ulogic_vector(CHANNELS - 1 downto 0);
    hottest : out natural range 0 to CHANNELS - 1
  );
end entity adc_logger;

architecture rtl of adc_logger is
  constant VREF       : voltage := voltage'value(VREF_STR);
  constant LIMIT_C    : celsius := celsius'value(LIMIT);
  constant LIMIT_CODE : natural := from_celsius(LIMIT_C, VREF, BITS);

  subtype bank_t is channel_array(open)(name(1 to 8), raw(BITS - 1 downto 0), peak(BITS - 1 downto 0));

  function initial_bank return bank_t is
    variable bank : bank_t(0 to CHANNELS - 1);
  begin
    for i in bank'range loop
      bank(i).name := channel_name(i);
      bank(i).raw  := (others => '0');
      bank(i).peak := (others => '0');
    end loop;
    return bank;
  end function;

  constant RESET_BANK : bank_t := initial_bank;
  signal bank         : RESET_BANK'subtype := RESET_BANK;

  subtype entry_t is RESET_BANK'element;
  subtype code_t is RESET_BANK(0).raw'subtype;
begin
  assert LIMIT_C <= ambient'high
    report "limit " & celsius'image(LIMIT_C) & " beyond sensor range" severity failure;
  assert LIMIT_CODE < 2 ** BITS report "limit not representable" severity failure;

  capture : process (clk) is
    variable entry : entry_t;
    variable floor : code_t := (others => '0');
  begin
    if rising_edge(clk) then
      if rst = '1' then
        bank <= RESET_BANK;
      elsif valid = '1' then
        entry := bank(channel);
        entry.raw := code;
        if code > maximum(entry.peak, floor) then
          entry.peak := code;
        end if;
        bank(channel) <= entry;
      end if;
    end if;
  end process capture;

  evaluate : process (all) is
    variable best : natural range 0 to CHANNELS - 1;
  begin
    best := 0;
    for i in bank'range loop
      alarm(i) <= '1' when to_integer(bank(i).raw) > LIMIT_CODE else '0';
      if bank(i).peak > bank(best).peak then
        best := i;
      end if;
    end loop;
    hottest <= best;
  end process evaluate;
end architecture rtl;
