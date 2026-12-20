library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.isa_pkg.all;

entity core is
  generic (ADDR_BITS : positive := 8);
  port (
    clk        : in  std_ulogic;
    rst        : in  std_ulogic;
    imem_addr  : out unsigned(ADDR_BITS - 1 downto 0);
    imem_data  : in  word;
    dmem_addr  : out unsigned(ADDR_BITS - 1 downto 0);
    dmem_wdata : out word;
    dmem_we    : out std_ulogic;
    dmem_rdata : in  word;
    halted     : out std_ulogic
  );
end entity core;

architecture pipelined of core is
  subtype pc_t is unsigned(ADDR_BITS - 1 downto 0);

  type if_id_t is record
    valid : boolean;
    pc    : pc_t;
    raw   : word;
  end record;

  type id_ex_t is record
    valid : boolean;
    pc    : pc_t;
    inst  : instruction;
    a, b  : word;
  end record;

  type ex_mem_t is record
    valid  : boolean;
    inst   : instruction;
    result : word;
    store  : word;
  end record;

  type mem_wb_t is record
    valid : boolean;
    inst  : instruction;
    value : word;
  end record;

  constant ZERO_WORD : word := (others => '0');
  constant ZERO_PC   : pc_t := (others => '0');

  signal pc        : pc_t;
  signal if_id     : if_id_t;
  signal id_ex     : id_ex_t;
  signal ex_mem    : ex_mem_t;
  signal mem_wb    : mem_wb_t;
  signal decoded   : instruction;
  signal uses_rs2  : boolean;
  signal rs1_data  : word;
  signal rs2_data  : word;
  signal wb_en     : std_ulogic;
  signal fwd_a     : word;
  signal fwd_b     : word;
  signal alu_a     : word;
  signal alu_b     : word;
  signal alu_f     : alu_func;
  signal alu_y     : word;
  signal alu_zero  : std_ulogic;
  signal stall     : boolean;
  signal taken     : boolean;
  signal target    : pc_t;
  signal halt_seen : std_ulogic;

  function sext(imm : integer) return word is
  begin
    return std_ulogic_vector(to_signed(imm, XLEN));
  end function;
begin
  imem_addr <= pc;

  dec : entity work.decoder
    port map (raw => if_id.raw, inst => decoded, uses_rs2 => uses_rs2);

  regs : entity work.regfile
    generic map (WIDTH => XLEN, DEPTH => NREGS)
    port map (
      clk => clk,
      ra1 => decoded.rs1,
      ra2 => decoded.rs2,
      rd1 => rs1_data,
      rd2 => rs2_data,
      we  => wb_en,
      wa  => mem_wb.inst.rd,
      wd  => mem_wb.value
    );

  wb_en <= '1' when mem_wb.valid and writes_rd(mem_wb.inst) else '0';

  stall <= if_id.valid and id_ex.valid and id_ex.inst.op = OP_LW and id_ex.inst.rd /= 0
           and (id_ex.inst.rd = decoded.rs1 or (uses_rs2 and id_ex.inst.rd = decoded.rs2));

  forwarding : process (all) is
    impure function pick(r : reg_index; from_regs : word) return word is
    begin
      if r = 0 then
        return ZERO_WORD;
      elsif ex_mem.valid and writes_rd(ex_mem.inst) and ex_mem.inst.op /= OP_LW and ex_mem.inst.rd = r then
        return ex_mem.result;
      elsif mem_wb.valid and writes_rd(mem_wb.inst) and mem_wb.inst.rd = r then
        return mem_wb.value;
      else
        return from_regs;
      end if;
    end function pick;
  begin
    fwd_a <= pick(id_ex.inst.rs1, id_ex.a);
    fwd_b <= pick(id_ex.inst.rs2, id_ex.b);
  end process forwarding;

  alu_a <= ZERO_WORD when id_ex.inst.op = OP_LUI else fwd_a;

  with id_ex.inst.op select alu_b <=
    fwd_b when OP_ALU | OP_BEQ | OP_BNE,
    std_ulogic_vector(shift_left(to_unsigned(id_ex.inst.imm, XLEN), 7)) when OP_LUI,
    sext(id_ex.inst.imm) when others;

  with id_ex.inst.op select alu_f <=
    id_ex.inst.func when OP_ALU,
    F_SUB when OP_BEQ | OP_BNE,
    F_ADD when others;

  ex_alu : entity work.alu
    generic map (WIDTH => XLEN)
    port map (a => alu_a, b => alu_b, func => alu_f, y => alu_y, zero => alu_zero);

  taken <= id_ex.valid and ((id_ex.inst.op = OP_BEQ and alu_zero = '1')
                            or (id_ex.inst.op = OP_BNE and alu_zero = '0')
                            or id_ex.inst.op = OP_JMP);
  target <= unsigned(signed(id_ex.pc) + to_signed(id_ex.inst.imm + 1, ADDR_BITS));

  pipeline : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        pc        <= ZERO_PC;
        if_id     <= (valid => false, pc => ZERO_PC, raw => ZERO_WORD);
        id_ex     <= (valid => false, pc => ZERO_PC, inst => BUBBLE, a => ZERO_WORD, b => ZERO_WORD);
        ex_mem    <= (valid => false, inst => BUBBLE, result => ZERO_WORD, store => ZERO_WORD);
        mem_wb    <= (valid => false, inst => BUBBLE, value => ZERO_WORD);
        halt_seen <= '0';
      else
        mem_wb.valid <= ex_mem.valid;
        mem_wb.inst  <= ex_mem.inst;
        mem_wb.value <= dmem_rdata when ex_mem.inst.op = OP_LW else ex_mem.result;

        ex_mem <= (valid => id_ex.valid, inst => id_ex.inst, result => alu_y, store => fwd_b);

        if id_ex.valid and id_ex.inst.op = OP_HALT then
          halt_seen <= '1';
        end if;

        if taken or (id_ex.valid and id_ex.inst.op = OP_HALT) then
          id_ex.valid <= false;
          if_id.valid <= false;
          if taken then
            pc <= target;
          end if;
        elsif stall then
          id_ex.valid <= false;
        else
          id_ex <= (valid => if_id.valid, pc => if_id.pc, inst => decoded, a => rs1_data, b => rs2_data);
          if halt_seen = '0' then
            if_id <= (valid => true, pc => pc, raw => imem_data);
            pc    <= pc + 1;
          else
            if_id.valid <= false;
          end if;
        end if;
      end if;
    end if;
  end process pipeline;

  dmem_addr  <= unsigned(ex_mem.result(ADDR_BITS - 1 downto 0));
  dmem_wdata <= ex_mem.store;
  dmem_we    <= '1' when ex_mem.valid and ex_mem.inst.op = OP_SW else '0';
  halted     <= halt_seen;
end architecture pipelined;
