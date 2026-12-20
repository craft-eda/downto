library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

-- True dual-port RAM over an arbitrary word type. The initial contents come
-- from a generic function of the address.
entity dp_ram is
  generic (
    type word_t;
    DEPTH : positive;
    function init(address : natural) return word_t;
    READ_FIRST : boolean := true
  );
  port (
    clk_a  : in  std_ulogic;
    en_a   : in  std_ulogic;
    we_a   : in  std_ulogic;
    addr_a : in  natural range 0 to DEPTH - 1;
    din_a  : in  word_t;
    dout_a : out word_t;
    clk_b  : in  std_ulogic;
    en_b   : in  std_ulogic;
    we_b   : in  std_ulogic;
    addr_b : in  natural range 0 to DEPTH - 1;
    din_b  : in  word_t;
    dout_b : out word_t
  );
end entity dp_ram;

architecture rtl of dp_ram is
  type memory_t is array (0 to DEPTH - 1) of word_t;

  function initial_contents return memory_t is
    variable m : memory_t;
  begin
    for a in m'range loop
      m(a) := init(a);
    end loop;
    return m;
  end function;

  -- Both ports share one storage; a protected type serialises access.
  type memory_guard_t is protected
    impure function get(a : natural) return word_t;
    procedure set(a : natural; w : word_t);
  end protected memory_guard_t;

  type memory_guard_t is protected body
    variable contents : memory_t := initial_contents;
    impure function get(a : natural) return word_t is
    begin
      return contents(a);
    end function;
    procedure set(a : natural; w : word_t) is
    begin
      contents(a) := w;
    end procedure;
  end protected body memory_guard_t;

  shared variable memory : memory_guard_t;
begin
  port_a : process (clk_a) is
  begin
    if rising_edge(clk_a) and en_a = '1' then
      if READ_FIRST then
        dout_a <= memory.get(addr_a);
      end if;
      if we_a = '1' then
        memory.set(addr_a, din_a);
      end if;
      if not READ_FIRST then
        dout_a <= memory.get(addr_a);
      end if;
    end if;
  end process port_a;

  port_b : process (clk_b) is
  begin
    if rising_edge(clk_b) and en_b = '1' then
      if READ_FIRST then
        dout_b <= memory.get(addr_b);
      end if;
      if we_b = '1' then
        memory.set(addr_b, din_b);
      end if;
      if not READ_FIRST then
        dout_b <= memory.get(addr_b);
      end if;
    end if;
  end process port_b;
end architecture rtl;
