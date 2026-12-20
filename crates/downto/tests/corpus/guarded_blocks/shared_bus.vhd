library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package guard_pkg is
  subtype byte is unsigned(7 downto 0);
  type byte_vector is array (natural range <>) of byte;

  constant IDLE : byte := x"00";

  function merge(drivers : byte_vector) return byte;
  subtype bus_byte is merge byte;
end package guard_pkg;

package body guard_pkg is
  function merge(drivers : byte_vector) return byte is
    variable result : byte := IDLE;
  begin
    for i in drivers'range loop
      result := result or drivers(i);
    end loop;
    return result;
  end function merge;
end package body guard_pkg;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.guard_pkg.all;

entity shared_bus is
  generic (MASTERS : positive := 4);
  port (
    clk, rst   : in  std_ulogic;
    request    : in  std_ulogic_vector(0 to MASTERS - 1);
    payload    : in  byte_vector(0 to MASTERS - 1);
    grant_id   : out natural range 0 to MASTERS - 1;
    bus_value  : out byte;
    held_value : out byte;
    irq        : out std_logic
  );
end entity shared_bus;

architecture rtl of shared_bus is
  signal data_bus : bus_byte bus;
  signal held     : bus_byte register;
  signal irq_line : std_logic bus;
  signal grant    : natural range 0 to MASTERS - 1 := 0;
  signal active   : std_ulogic := '0';
  disconnect irq_line : std_logic after 2 ns;

begin
  arbitrate : process (clk) is
    variable next_grant : natural range 0 to MASTERS - 1;
  begin
    if rising_edge(clk) then
      if rst = '1' then
        grant  <= 0;
        active <= '0';
      else
        active     <= or request;
        next_grant := grant;
        for k in 1 to MASTERS loop
          if request((grant + k) mod MASTERS) = '1' then
            next_grant := (grant + k) mod MASTERS;
            exit;
          end if;
        end loop;
        grant <= next_grant;
      end if;
    end if;
  end process arbitrate;

  drivers : for i in 0 to MASTERS - 1 generate
    master : block (grant = i and active = '1' and request(i) = '1') is
    begin
      data_bus <= guarded payload(i);
      held     <= guarded payload(i) xor to_unsigned(i, byte'length);
      irq_line <= guarded '1' when payload(i)(7) = '1' else 'Z';
    end block master;
  end generate drivers;

  mirror : block is
    generic (SHIFT : natural);
    generic map (SHIFT => MASTERS mod 8);
    port (
      b : in  byte;
      r : out byte
    );
    port map (b => data_bus, r => bus_value);
  begin
    r <= rotate_left(b, SHIFT);
  end block mirror;

  sample : block (clk = '1') is
  begin
    held_value <= guarded held;
  end block sample;

  grant_id <= grant;
  irq      <= irq_line;
end architecture rtl;
