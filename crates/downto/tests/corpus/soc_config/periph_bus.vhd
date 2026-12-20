library ieee;
use ieee.std_logic_1164.all;
library soc_lib;
use soc_lib.periph_pkg.all;

entity periph_bus is
  generic (
    LAYOUT    : slot_layout := DEFAULT_LAYOUT;
    HAS_DEBUG : boolean     := true;
    TIMER_W   : positive    := 24
  );
  port (
    clk, rst : in  std_ulogic;
    addr     : in  std_ulogic_vector(7 downto 0);
    we       : in  std_ulogic;
    wdata    : in  word_t;
    rdata    : out word_t;
    pins     : out std_ulogic_vector(8 * count(LAYOUT, SLOT_GPIO) - 1 downto 0);
    irq      : out std_ulogic_vector(LAYOUT'length - 1 downto 0)
  );
end entity periph_bus;

architecture rtl of periph_bus is
  constant SLOTS : positive := LAYOUT'length;
  alias layout_n : slot_layout(0 to SLOTS - 1) is LAYOUT;

  component gpio_c is
    generic (N_PINS : positive := 8);
    port (
      clk, rst : in  std_ulogic;
      sel, we  : in  std_ulogic;
      wdata    : in  word_t;
      rdata    : out word_t;
      pins     : out std_ulogic_vector(N_PINS - 1 downto 0)
    );
  end component gpio_c;

  component timer_c is
    generic (WIDTH : positive);
    port (
      clk, rst : in  std_ulogic;
      sel, we  : in  std_ulogic;
      wdata    : in  word_t;
      rdata    : out word_t;
      expired  : out std_ulogic
    );
  end component timer_c;

  component monitor_c is
    port (clk : in std_ulogic; sel : in std_ulogic_vector; we : in std_ulogic);
  end component monitor_c;

  -- Index of the first GPIO pin owned by each slot.
  function pin_base(map_in : slot_layout; slot : natural) return natural is
  begin
    return 8 * count(map_in(map_in'left to slot), SLOT_GPIO) - 8;
  end function;

  signal sel     : std_ulogic_vector(0 to SLOTS - 1);
  signal results : word_vector(0 to SLOTS - 1);
begin
  decode : for i in 0 to SLOTS - 1 generate
    sel(i) <= '1' when select_slot(addr, SLOTS) = i else '0';
  end generate decode;

  slot : for i in 0 to SLOTS - 1 generate
    kind : if g_gpio : layout_n(i) = SLOT_GPIO generate
      u_gpio : component gpio_c
        generic map (N_PINS => 8)
        port map (
          clk   => clk,
          rst   => rst,
          sel   => sel(i),
          we    => we,
          wdata => wdata,
          rdata => results(i),
          pins  => pins(pin_base(layout_n, i) + 7 downto pin_base(layout_n, i))
        );
      irq(i) <= '0';
    elsif g_timer : layout_n(i) = SLOT_TIMER generate
      u_timer : component timer_c
        generic map (WIDTH => TIMER_W)
        port map (clk, rst, sel(i), we, wdata, results(i), irq(i));
    else g_empty : generate
      results(i) <= (others => '0');
      irq(i)     <= '0';
    end generate kind;
  end generate slot;

  rdata <= results(select_slot(addr, SLOTS));

  dbg : if on_g : HAS_DEBUG generate
    u_mon : component monitor_c port map (clk => clk, sel => sel, we => we);
  else off_g : generate
    assert SLOTS < 256 report "slot field overflows address" severity failure;
  end generate dbg;
end architecture rtl;

configuration bus_full of periph_bus is
  for rtl
    for slot
      for kind(g_gpio)
        for u_gpio : gpio_c
          use entity soc_lib.gpio(rtl);
        end for;
      end for;
      for kind(g_timer)
        for all : timer_c
          use entity soc_lib.timer(rtl);
        end for;
      end for;
    end for;
    for dbg(on_g)
      for u_mon : monitor_c
        use entity soc_lib.bus_monitor(rtl);
      end for;
    end for;
  end for;
end configuration bus_full;

-- Area-reduced build: latch GPIOs and leave the timers and monitor unbound.
configuration bus_lite of periph_bus is
  for rtl
    for slot
      for kind(g_gpio)
        for all : gpio_c
          use entity soc_lib.gpio(latched);
        end for;
      end for;
      for kind(g_timer)
        for all : timer_c
          use open;
        end for;
      end for;
    end for;
    for dbg(on_g)
      for all : monitor_c
        use open;
      end for;
    end for;
  end for;
end configuration bus_lite;
