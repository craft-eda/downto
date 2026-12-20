-- Turns a stream of set 2 scan codes into key events: an E0 prefix marks an
-- extended key and an F0 prefix a release. Tracks the shift keys.
library ieee;
use ieee.std_logic_1164.all;
library ps2_lib;
use ps2_lib.ps2_pkg.all;

entity ps2_decoder is
  port (
    clk        : in  std_ulogic;
    rst        : in  std_ulogic;
    code       : in  byte_t;
    code_valid : in  std_ulogic;
    event      : out key_event_t;
    ev_valid   : out std_ulogic;
    shifted    : out boolean;
    unknown    : out natural
  );
end entity ps2_decoder;

architecture rtl of ps2_decoder is
  signal extended  : boolean := false;
  signal releasing : boolean := false;
  signal shifts    : std_ulogic_vector(1 downto 0) := "00";  -- right, left
  signal n_unknown : natural := 0;
begin
  shifted <= shifts /= "00";
  unknown <= n_unknown;

  decode : process (clk) is
    variable key : keycap_t;
  begin
    if rising_edge(clk) then
      ev_valid <= '0';
      if rst = '1' then
        extended  <= false;
        releasing <= false;
        shifts    <= "00";
        n_unknown <= 0;
      elsif code_valid = '1' then
        case code is
          when PREFIX_EXTENDED =>
            extended <= true;
          when PREFIX_BREAK =>
            releasing <= true;
          when others =>
            key := lookup(code, extended);
            if key = KEY_NONE then
              n_unknown <= n_unknown + 1;
            else
              event    <= (key => key, make => not releasing, extended => extended);
              ev_valid <= '1';
              case key is
                when KEY_LSHIFT => shifts(0) <= '0' when releasing else '1';
                when KEY_RSHIFT => shifts(1) <= '0' when releasing else '1';
                when others     => null;
              end case;
            end if;
            extended  <= false;
            releasing <= false;
        end case;
      end if;
    end if;
  end process decode;
end architecture rtl;
