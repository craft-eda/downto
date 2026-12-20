library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity arbiter is
  generic (
    N           : positive := 4;
    ROUND_ROBIN : boolean  := true
  );
  port (
    clk   : in  std_ulogic;
    rst   : in  std_ulogic;
    req   : in  std_ulogic_vector(N - 1 downto 0);
    done  : in  std_ulogic;
    grant : out std_ulogic_vector(N - 1 downto 0);
    owner : out natural range 0 to N - 1
  );
end entity arbiter;

architecture rtl of arbiter is
  -- Lowest set bit wins; the result is one-hot or zero.
  function isolate_lowest(v : std_ulogic_vector) return std_ulogic_vector is
    variable result : std_ulogic_vector(v'range) := (others => '0');
  begin
    for i in v'reverse_range loop
      if v(i) = '1' then
        result(i) := '1';
        return result;
      end if;
    end loop;
    return result;
  end function;

  function encode(onehot : std_ulogic_vector) return natural is
  begin
    for i in onehot'range loop
      if onehot(i) = '1' then
        return i;
      end if;
    end loop;
    return 0;
  end function;

  function rotate_mask(last : natural) return std_ulogic_vector is
    variable mask : std_ulogic_vector(N - 1 downto 0) := (others => '0');
  begin
    for i in mask'range loop
      if i > last then
        mask(i) := '1';
      end if;
    end loop;
    return mask;
  end function;

  signal current : std_ulogic_vector(N - 1 downto 0);
  signal last    : natural range 0 to N - 1;
  signal pick    : std_ulogic_vector(N - 1 downto 0);
begin
  fixed : if not ROUND_ROBIN generate
    pick <= isolate_lowest(req);
  else generate
    signal masked : std_ulogic_vector(N - 1 downto 0);
  begin
    masked <= req and rotate_mask(last);
    pick   <= isolate_lowest(masked) when or masked else isolate_lowest(req);
  end generate fixed;

  process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        current <= (others => '0');
        last    <= N - 1;
      elsif (current = (current'range => '0')) or done = '1' then
        current <= pick;
        if or pick then
          last <= encode(pick);
        end if;
      end if;
    end if;
  end process;

  grant <= current;
  owner <= last;
end architecture rtl;
