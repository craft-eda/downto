-- HDLC receiver: flag detection, removal of stuffed zeros, byte assembly
-- and FCS check. The last two bytes of a frame are its FCS, so data bytes
-- leave through a two-byte delay line and the FCS never reaches out_data.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.hdlc_pkg.all;

entity hdlc_rx is
  port (
    clk       : in  std_ulogic;
    rst       : in  std_ulogic;
    bit_en    : in  std_ulogic;
    rx_bit    : in  std_ulogic;
    out_data  : out byte_t;
    out_valid : out std_ulogic;
    out_end   : out std_ulogic;
    out_ok    : out std_ulogic;
    aborts    : out natural
  );
end entity hdlc_rx;

architecture rtl of hdlc_rx is
  -- Bits of a flag that reach the byte assembler before the flag is
  -- recognised: its leading zero and five ones.
  constant FLAG_PREFIX : natural := 6;

  signal ones     : natural range 0 to 7 := 0;
  signal assembly : byte_t := (others => '0');
  signal bitcount : natural range 0 to 7 := 0;
  signal delay    : byte_array_t(1 to 2);
  signal held     : natural range 0 to 2 := 0;
  signal in_frame : boolean := false;
  signal fcs      : fcs_t := FCS_INIT;
  signal n_abort  : natural := 0;
begin
  aborts <= n_abort;

  deframe : process (clk) is
    variable byte : byte_t;

    procedure restart is
    begin
      bitcount <= 0;
      held     <= 0;
      fcs      <= FCS_INIT;
    end procedure restart;
  begin
    if rising_edge(clk) then
      out_valid <= '0';
      out_end   <= '0';
      if rst = '1' then
        ones     <= 0;
        in_frame <= false;
        n_abort  <= 0;
        restart;
      elsif bit_en = '1' then
        if rx_bit = '1' then
          if ones = 7 then
            null;  -- the line is idle or aborting; wait for a flag
          elsif ones = 6 then
            ones <= 7;
            if in_frame then
              n_abort <= n_abort + 1;
            end if;
            in_frame <= false;
          else
            ones <= ones + 1;
          end if;
        end if;

        -- Classify the bit: data, stuffed zero, end of flag, or none.
        if rx_bit = '0' and ones = MAX_ONES then
          ones <= 0;  -- stuffed zero: drop it
        elsif rx_bit = '0' and ones = 6 then
          ones <= 0;
          if in_frame and held = 2 and bitcount = FLAG_PREFIX then
            out_end <= '1';
            out_ok  <= '1' when fcs = FCS_GOOD else '0';
          end if;
          in_frame <= true;
          restart;
        elsif in_frame and ones < 6 and not (rx_bit = '1' and ones = MAX_ONES) then
          if rx_bit = '0' then
            ones <= 0;
          end if;
          byte := rx_bit & assembly(7 downto 1);
          assembly <= byte;
          if bitcount = 7 then
            bitcount <= 0;
            fcs      <= fcs_byte(fcs, byte);
            delay    <= delay(2) & byte;
            if held = 2 then
              out_data  <= delay(1);
              out_valid <= '1';
            else
              held <= held + 1;
            end if;
          else
            bitcount <= bitcount + 1;
          end if;
        elsif rx_bit = '0' then
          ones <= 0;
        end if;
      end if;
    end if;
  end process deframe;
end architecture rtl;
