-- SPI (mode 0) command sequencer for a serial NOR flash. One SPI bit takes
-- two clock cycles: SCLK low while MOSI changes, then SCLK high while both
-- sides sample.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.flash_pkg.all;

entity flash_ctrl is
  generic (MAX_LEN : positive := 256);
  port (
    clk, rst   : in  std_ulogic;
    start      : in  std_ulogic;
    cmd        : in  command_t;
    addr       : in  unsigned(23 downto 0);
    len        : in  natural range 0 to MAX_LEN;
    busy       : out std_ulogic;
    byte_index : out natural range 0 to MAX_LEN;
    wdata      : in  byte_t;
    rvalid     : out std_ulogic;
    rdata      : out byte_t;
    sclk       : out std_ulogic;
    cs_n       : out std_ulogic;
    mosi       : out std_ulogic;
    miso       : in  std_ulogic);
end entity flash_ctrl;

architecture rtl of flash_ctrl is
  signal phase     : phase_t := idle;
  signal cur       : command_t := cmd_none;
  signal a         : unsigned(23 downto 0) := (others => '0');
  signal remaining : natural range 0 to MAX_LEN := 0;
  signal left      : natural range 0 to 3 := 0;
  signal index     : natural range 0 to MAX_LEN := 0;
  signal bit_cnt   : natural range 0 to 7 := 7;
  signal sr        : byte_t := (others => '0');
  signal rx        : byte_t := (others => '0');
  signal sclk_r    : std_ulogic := '0';
begin
  sequencer : process (clk) is
    variable addr_bytes : natural range 0 to 3;
    variable dummy_bits : natural range 0 to 8;
    variable reading    : boolean;
    variable byte_in    : byte_t;

    -- Enter the data phase, or finish when there is nothing to transfer.
    procedure begin_data (constant count : in natural) is
    begin
      if count = 0 then
        phase <= finish;
      elsif reading then
        phase <= data_in;
      else
        phase <= data_out;
        sr    <= wdata;
        index <= 1;
      end if;
    end procedure begin_data;
  begin
    if rising_edge(clk) then
      rvalid <= '0';

      with cur select addr_bytes :=
        3 when cmd_read | cmd_fast_read | cmd_pp | cmd_se,
        0 when others;
      dummy_bits := 8 when cur = cmd_fast_read else 0;
      reading    := cur = cmd_read or cur = cmd_fast_read or cur = cmd_rdsr or cur = cmd_rdid;

      if rst = '1' then
        phase  <= idle;
        sclk_r <= '0';
        index  <= 0;
      else
        case phase is
          when idle =>
            sclk_r <= '0';
            if start = '1' then
              cur       <= cmd;
              a         <= addr;
              remaining <= len;
              sr        <= opcode_of(cmd);
              bit_cnt   <= 7;
              index     <= 0;
              phase     <= opcode;
            end if;

          when finish =>
            phase <= idle;

          when others =>
            if sclk_r = '0' then
              -- Rising SCLK: sample MISO.
              sclk_r <= '1';
              rx     <= rx(6 downto 0) & miso;
            else
              -- Falling SCLK: shift out the next bit or move on.
              sclk_r <= '0';
              if bit_cnt /= 0 then
                bit_cnt <= bit_cnt - 1;
                sr      <= sr(6 downto 0) & '0';
              else
                bit_cnt <= 7;
                case phase is
                  when opcode =>
                    if addr_bytes > 0 then
                      phase <= address;
                      sr    <= std_ulogic_vector(a(23 downto 16));
                      left  <= addr_bytes - 1;
                    else
                      begin_data(remaining);
                    end if;
                  when address =>
                    if left = 2 then
                      sr <= std_ulogic_vector(a(15 downto 8));
                    elsif left = 1 then
                      sr <= std_ulogic_vector(a(7 downto 0));
                    end if;
                    if left > 0 then
                      left <= left - 1;
                    elsif dummy_bits > 0 then
                      phase <= dummy;
                      sr    <= (others => '0');
                    else
                      begin_data(remaining);
                    end if;
                  when dummy =>
                    begin_data(remaining);
                  when data_out =>
                    if remaining > 1 then
                      sr    <= wdata;
                      index <= index + 1;
                    else
                      phase <= finish;
                    end if;
                    remaining <= remaining - 1;
                  when data_in =>
                    byte_in := rx;
                    rvalid  <= '1';
                    rdata   <= byte_in;
                    index   <= index + 1;
                    if remaining = 1 then
                      phase <= finish;
                    end if;
                    remaining <= remaining - 1;
                  when others =>
                    null;
                end case;
              end if;
            end if;
        end case;
      end if;
    end if;
  end process sequencer;

  pins : process (all) is
  begin
    cs_n <= '1' when phase = idle or phase = finish else '0';
    with phase select mosi <=
      sr(7) when opcode | address | dummy | data_out,
      '0'   when others;
    busy <= '0' when phase = idle and start = '0' else '1';
    sclk <= sclk_r;
  end process pins;

  byte_index <= index;
end architecture rtl;
