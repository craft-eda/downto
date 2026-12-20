context work.bus_ctx;
use work.bus_types.all;

entity bus_target is
  generic (
    BASE  : unsigned(15 downto 0) := x"0000";
    WORDS : positive := 16;
    KIND  : target_kind_t := RAM
  );
  port (
    clk   : in  std_ulogic;
    txn   : in  txn_t(addr(15 downto 0), data(31 downto 0));
    sel   : out std_ulogic;
    rdata : out std_logic_vector(31 downto 0);
    irq   : out std_ulogic
  );
end entity bus_target;

-- Single-cycle response.
architecture fast of bus_target is
  type mem_t is array (0 to WORDS - 1) of std_ulogic_vector(31 downto 0);
  signal mem  : mem_t := (others => DEVICE_ID & x"0000");
  signal hit  : boolean;
  signal slot : natural range 0 to WORDS - 1;
begin
  hit  <= txn.addr >= BASE and txn.addr < BASE + WORDS;
  slot <= to_integer(txn.addr - BASE) mod WORDS;
  sel  <= '1' when hit else '0';

  process (clk) is
  begin
    if rising_edge(clk) then
      if hit and txn.write = '1' and KIND /= ROM then
        mem(slot) <= txn.data;
      end if;
    end if;
  end process;

  rdata <= mem(slot) when hit else (others => 'Z');
  irq   <= '1' when hit and KIND = \I/O\ and txn.write = '1' else '0';
end architecture fast;

-- Registered read data, one wait state.
architecture slow of bus_target is
  type rom_t is array (0 to WORDS - 1) of std_ulogic_vector(31 downto 0);

  function fill return rom_t is
    variable r : rom_t;
  begin
    for i in r'range loop
      r(i) := std_ulogic_vector(to_unsigned(i * 16#0101#, 16)) & DEVICE_ID;
    end loop;
    return r;
  end function;

  constant CONTENTS : rom_t := fill;
  signal q   : std_ulogic_vector(31 downto 0) := (others => '0');
  signal hit : std_ulogic := '0';
begin
  process (clk) is
  begin
    if rising_edge(clk) then
      hit <= '0';
      if txn.addr >= BASE and txn.addr < BASE + WORDS then
        hit <= '1';
        q   <= CONTENTS(to_integer(txn.addr - BASE));
      end if;
    end if;
  end process;

  sel   <= hit;
  rdata <= q when hit = '1' else (others => 'Z');
  irq   <= '0';
end architecture slow;
