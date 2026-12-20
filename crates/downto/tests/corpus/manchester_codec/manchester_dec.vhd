-- Manchester receiver with an oversampling clock. The first transition
-- after idle is taken as a mid-bit transition; afterwards transitions within
-- three quarters of a bit are bit boundaries and are ignored. Without a
-- mid-bit transition for five quarters of a bit the receiver loses lock,
-- which ends the frame.
library ieee;
use ieee.std_logic_1164.all;
use work.line_pkg.all;

entity manchester_dec is
  generic (
    OVERSAMPLE : positive := 8
  );
  port (
    clk       : in  std_ulogic;
    rst       : in  std_ulogic;
    line_in   : in  std_ulogic;
    out_data  : out byte_t;
    out_valid : out std_ulogic;
    out_end   : out std_ulogic;
    locked    : out std_ulogic
  );
end entity manchester_dec;

architecture rtl of manchester_dec is
  constant BOUNDARY_WINDOW : natural := 3 * OVERSAMPLE / 4;
  constant LOCK_TIMEOUT    : natural := 5 * OVERSAMPLE / 4;

  signal sync      : std_ulogic_vector(2 downto 0) := "000";
  signal since     : natural range 0 to LOCK_TIMEOUT + 1 := 0;
  signal in_lock   : std_ulogic := '0';
  signal bit_valid : std_ulogic := '0';
  signal bit_value : std_ulogic := '0';

  type frame_state_t is (HUNT, PAYLOAD);
  signal frame_state : frame_state_t := HUNT;
  signal window      : byte_t := (others => '0');
  signal count       : natural range 0 to 7 := 0;
begin
  locked <= in_lock;

  recover : process (clk) is
    alias level    : std_ulogic is sync(1);
    alias previous : std_ulogic is sync(2);
  begin
    if rising_edge(clk) then
      sync      <= sync(1 downto 0) & line_in;
      bit_valid <= '0';
      if rst = '1' then
        in_lock <= '0';
        since   <= 0;
      elsif level /= previous and (in_lock = '0' or since >= BOUNDARY_WINDOW) then
        bit_value <= level;
        bit_valid <= '1';
        in_lock   <= '1';
        since     <= 0;
      elsif since > LOCK_TIMEOUT then
        in_lock <= '0';
      else
        since <= since + 1;
      end if;
    end if;
  end process recover;

  deframe : process (clk) is
    variable shifted : byte_t;
  begin
    if rising_edge(clk) then
      out_valid <= '0';
      out_end   <= '0';
      if rst = '1' or in_lock = '0' then
        if frame_state = PAYLOAD and rst = '0' then
          out_end <= '1';
        end if;
        frame_state <= HUNT;
        window      <= (others => '0');
        count       <= 0;
      elsif bit_valid = '1' then
        shifted := bit_value & window(7 downto 1);
        window  <= shifted;
        case frame_state is
          when HUNT =>
            if shifted = SFD_BYTE then
              frame_state <= PAYLOAD;
              count       <= 0;
            end if;
          when PAYLOAD =>
            if count = 7 then
              out_data  <= shifted;
              out_valid <= '1';
              count     <= 0;
            else
              count <= count + 1;
            end if;
        end case;
      end if;
    end if;
  end process deframe;
end architecture rtl;
