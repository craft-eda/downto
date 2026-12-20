-- SPI target with eight byte registers, burst reads and writes, a device
-- identifier and a clear command. All four SPI modes are selectable.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library spi_lib;
use spi_lib.spi_pkg.all;

entity spi_slave is
  generic (
    MODE : natural range 0 to 3 := 0
  );
  port (
    clk      : in  std_ulogic;
    rst      : in  std_ulogic;
    sclk     : in  std_ulogic;
    cs_n     : in  std_ulogic;
    mosi     : in  std_ulogic;
    miso     : out std_ulogic;
    regs     : out reg_file_t;
    activity : out std_ulogic_vector(1 downto 0)
  );
end entity spi_slave;

architecture rtl of spi_slave is
  signal sclk_rise, sclk_fall, cs_active, cs_start, mosi_s : std_ulogic;
  signal sample_edge, shift_edge : std_ulogic;
  signal state    : spi_state_t := ST_COMMAND;
  signal reg_file : reg_file_t := (others => (others => '0'));
  signal rx_shift : byte_t := (others => '0');
  signal tx_shift : byte_t := STATUS_BYTE;
  signal count    : natural range 0 to 7 := 0;
  signal pointer  : reg_index_t := 0;
begin
  sync : entity spi_lib.spi_sync
    port map (
      clk => clk, sclk => sclk, cs_n => cs_n, mosi => mosi,
      sclk_rise => sclk_rise, sclk_fall => sclk_fall,
      cs_active => cs_active, cs_start => cs_start, mosi_s => mosi_s);

  -- The leading edge leaves the idle level. CPHA 0 samples on it, CPHA 1
  -- on the trailing edge.
  with MODE select
    sample_edge <= sclk_rise when 0 | 3,
                   sclk_fall when 1 | 2;
  with MODE select
    shift_edge <= sclk_fall when 0 | 3,
                  sclk_rise when others;

  miso <= tx_shift(7) when cs_active = '1' else 'Z';
  regs <= reg_file;

  -- Status lines: which kind of transfer is in progress.
  with state select activity <=
    "01" when ST_READ | ST_ID,
    "10" when ST_WRITE,
    "00" when others;

  engine : process (clk) is
    variable byte : byte_t;
  begin
    if rising_edge(clk) then
      if rst = '1' then
        state    <= ST_COMMAND;
        reg_file <= (others => (others => '0'));
        count    <= 0;
        tx_shift <= STATUS_BYTE;
      elsif cs_active = '0' then
        state <= ST_COMMAND;
        count <= 0;
      else
        if cs_start = '1' then
          tx_shift <= STATUS_BYTE;
        end if;

        if shift_edge = '1' then
          if count /= 0 then
            tx_shift <= tx_shift(6 downto 0) & '0';
          else
            case state is
              when ST_READ =>
                tx_shift <= reg_file(pointer);
                pointer  <= (pointer + 1) mod REG_COUNT;
              when ST_ID =>
                tx_shift <= DEVICE_ID;
              when ST_COMMAND | ST_WRITE | ST_IGNORE =>
                tx_shift <= STATUS_BYTE;
            end case;
          end if;
        end if;

        if sample_edge = '1' then
          byte     := rx_shift(6 downto 0) & mosi_s;
          rx_shift <= byte;
          count    <= (count + 1) mod 8;
          if count = 7 then
            case state is
              when ST_COMMAND =>
                pointer <= reg_field(byte);
                case? byte is
                  when CMD_READ_ID => state <= ST_ID;
                  when CMD_READ    => state <= ST_READ;
                  when CMD_WRITE   => state <= ST_WRITE;
                  when CMD_CLEAR   =>
                    reg_file <= (others => (others => '0'));
                    state    <= ST_IGNORE;
                  when others => state <= ST_IGNORE;
                end case?;
              when ST_WRITE =>
                reg_file(pointer) <= byte;
                pointer <= (pointer + 1) mod REG_COUNT;
              when others =>
                null;
            end case;
          end if;
        end if;
      end if;
    end if;
  end process engine;
end architecture rtl;
