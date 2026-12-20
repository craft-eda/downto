-- PS/2 device-to-host receiver: filters the device clock, samples data on
-- its falling edges and checks start, odd parity and stop bits.
library ieee;
use ieee.std_logic_1164.all;
library ps2_lib;
use ps2_lib.ps2_pkg.all;

entity ps2_rx is
  generic (
    FILTER  : positive := 4;    -- samples a clock level must persist
    TIMEOUT : positive := 2000  -- clocks without an edge abandon a frame
  );
  port (
    clk      : in  std_ulogic;
    rst      : in  std_ulogic;
    ps2_clk  : in  std_logic;
    ps2_data : in  std_logic;
    code     : out byte_t;
    valid    : out std_ulogic;
    error    : out std_ulogic
  );
end entity ps2_rx;

architecture rtl of ps2_rx is
  signal clk_sync  : std_ulogic_vector(1 downto 0) := "11";
  signal data_sync : std_ulogic_vector(1 downto 0) := "11";
  signal history   : std_ulogic_vector(FILTER - 1 downto 0) := (others => '1');
  signal filtered  : std_ulogic := '1';
  signal frame     : std_ulogic_vector(10 downto 0) := (others => '0');
  signal count     : natural range 0 to 11 := 0;
  signal idle      : natural range 0 to TIMEOUT := 0;
begin
  sample : process (clk) is
    constant ALL_LOW  : std_ulogic_vector(FILTER - 1 downto 0) := (others => '0');
    constant ALL_HIGH : std_ulogic_vector(FILTER - 1 downto 0) := (others => '1');
    variable bits     : std_ulogic_vector(10 downto 0);
    variable fell     : boolean;
  begin
    if rising_edge(clk) then
      clk_sync  <= clk_sync(0) & to_x01(ps2_clk);
      data_sync <= data_sync(0) & to_x01(ps2_data);
      history   <= history(FILTER - 2 downto 0) & clk_sync(1);
      valid     <= '0';
      error     <= '0';
      fell      := false;
      if history = ALL_LOW and filtered = '1' then
        filtered <= '0';
        fell     := true;
      elsif history = ALL_HIGH then
        filtered <= '1';
      end if;

      if rst = '1' then
        count <= 0;
        idle  <= 0;
      elsif fell then
        bits := data_sync(1) & frame(10 downto 1);
        frame <= bits;
        if count = 10 then
          count <= 0;
          -- bits(0) start, bits(8 downto 1) data, bits(9) parity, bits(10) stop
          if bits(0) = '0' and bits(10) = '1' and bits(9) = odd_parity(bits(8 downto 1)) then
            code  <= bits(8 downto 1);
            valid <= '1';
          else
            error <= '1';
          end if;
        else
          count <= count + 1;
        end if;
        idle <= 0;
      elsif count /= 0 then
        if idle = TIMEOUT then
          count <= 0;
          idle  <= 0;
          error <= '1';
        else
          idle <= idle + 1;
        end if;
      end if;
    end if;
  end process sample;
end architecture rtl;
