package main

import (
	"bufio"
	"fmt"
	"os"
	"strconv"
	"strings"

	"github.com/vhavlena/z3-go/z3"
)

type Optype int

const (
	At Optype = iota
	Between
	From
	EdgeOfBetween
)

var OpName = map[Optype]string{
	At:      "at",
	Between: "between",
	From:    "from",
}

type Coords struct {
	X int
	Y int
}

type Instruction struct {
	Name string
	X    int
	Y    int
	Op   Optype
	A    string
	B    string
}

func (c Coords) Add(ins Instruction) Coords {
	return Coords{X: c.X + ins.X, Y: c.Y + ins.Y}
}

type Instructions struct {
	Pos     map[string]Coords
	All     map[string][]Instruction
	Visited map[string]bool
	Unknown map[string]bool
}

func (is *Instructions) Boil() {
	done := 0
	for done == 0 {
		done = 1
		for n, _ := range is.All {
			if _, ok := is.Pos[n]; ok {
				continue
			}
			is.Visited = map[string]bool{}
			c, err := is.Resolve(n)
			if err == nil {
				is.Pos[n] = c
				done = 0
			}
		}
	}
	for n, _ := range is.All {
		if _, ok := is.Pos[n]; !ok {
			is.Unknown[n] = true
			//			fmt.Printf("Unresolved: %s !!\n", n)
		}
	}

}
func (is *Instructions) Resolve(item string) (Coords, error) {
	var ops []Instruction
	var ok bool
	// fmt.Printf("Resolve: %s\n", item)
	if known, ok := is.Pos[item]; ok {
		//	fmt.Printf("Found: %v\n", known)
		return known, nil
	}
	if v, ok := is.Visited[item]; ok && v {
		//	fmt.Printf("Visited: %s\n", item)
		return Coords{}, fmt.Errorf("Visited")
	} else {
		is.Visited[item] = true
	}
	if ops, ok = is.All[item]; !ok {
		return Coords{}, fmt.Errorf("Item %s not found", item)
	}
	for _, op := range ops {
		switch op.Op {
		case At:
			c := Coords{X: op.X, Y: op.Y}
			is.Pos[item] = c
			//		fmt.Printf("-- At: %v\n", c)
			return c, nil
		case From:
			c, err := is.Resolve(op.A)
			if err != nil {
				continue
			}
			c1 := c.Add(op)
			is.Pos[item] = c1
			//		fmt.Printf("-- %s from: %v\n", item, c1)
			return c1, nil
		case Between: // A X B
			a, err := is.Resolve(op.A)
			if err != nil {
				continue
			}
			b, err := is.Resolve(op.B)
			if err != nil {
				continue
			}
			c := Coords{X: (a.X + b.X) / 2, Y: (a.Y + b.Y) / 2}
			is.Pos[item] = c
			//		fmt.Printf("-- %s between: %v\n", item, c)
			return c, nil
		case EdgeOfBetween: // X A B
			a, err := is.Resolve(op.A)
			if err != nil {
				continue
			}
			b, err := is.Resolve(op.B)
			if err != nil {
				continue
			}
			c := Coords{X: a.X - (b.X - a.X), Y: a.Y - (b.Y - a.Y)}
			is.Pos[item] = c
			//		fmt.Printf("-- %s edge of between: %s %s :  %v\n", item, op.A, op.B, c)
			return c, nil
		}
	}
	return Coords{}, fmt.Errorf("Unsolved ops: %v", ops)
}

func Parse(line string) (Instruction, error) {
	words := strings.Fields(line)
	if len(words) < 4 {
		return Instruction{}, fmt.Errorf("Problem parsing %s", line)
	}
	res := Instruction{
		Name: words[0],
	}
	if words[2] == "at" {
		res.Op = At
		xy := strings.Split(words[3], ",")
		if len(xy) != 2 {
			return Instruction{}, fmt.Errorf("Problem parsing %s in %s", words[3], line)
		}
		res.X, _ = strconv.Atoi(xy[0])
		res.Y, _ = strconv.Atoi(xy[1])
		return res, nil
	}
	if words[2] == "between" {
		res.Op = Between
		res.A = words[3]
		res.B = words[5]
		return res, nil
	}
	if words[3] == "from" {
		res.Op = From
		xy := strings.Split(words[2], ",")
		if len(xy) != 2 {
			return Instruction{}, fmt.Errorf("Problem parsing %s in %s", words[2], line)
		}
		res.X, _ = strconv.Atoi(xy[0])
		res.Y, _ = strconv.Atoi(xy[1])
		res.A = words[4]
		return res, nil
	}
	return res, fmt.Errorf("Problem parsing %s", line)
}

func (is *Instructions) Add(i Instruction) {
	if _, ok := is.All[i.Name]; !ok {
		is.All[i.Name] = []Instruction{}
	}
	is.All[i.Name] = append(is.All[i.Name], i)
}

func (is *Instructions) TraceDependenciesRec(item string, deps map[string]bool) {
	if _, ok := deps[item]; ok {
		return
	}
	deps[item] = true
	for _, op := range is.All[item] {
		switch op.Op {
		case From:
			is.TraceDependenciesRec(op.A, deps)
		case Between:
			is.TraceDependenciesRec(op.A, deps)
			is.TraceDependenciesRec(op.B, deps)
		case EdgeOfBetween:
			is.TraceDependenciesRec(op.A, deps)
			is.TraceDependenciesRec(op.B, deps)
		}
	}
}

func (is *Instructions) DoZ3() {
	cfg := z3.NewConfig()
	defer cfg.Close()
	ctx := z3.NewContext(cfg)
	realSort := ctx.RealSort()
	vals := map[string](z3.AST){}
	XDeps := map[string]bool{}
	is.TraceDependenciesRec("X", XDeps)
	fmt.Printf("XDeps: %v\n", XDeps)
	for vn := range XDeps {
		vals[vn+".x"] = ctx.Const(vn+".x", realSort)
		vals[vn+".y"] = ctx.Const(vn+".y", realSort)
		fmt.Printf("(declare-const %s.x Real)\n", vn)
		fmt.Printf("(declare-const %s.y Real)\n", vn)
	}
	lit := func(v int) z3.AST {
		return ctx.RealVal(strconv.Itoa(v))
	}
	solver := ctx.NewSolver()
	for vn := range XDeps {
		Tx, _ := vals[vn+".x"]
		Ty, _ := vals[vn+".y"]
		for _, op := range is.All[vn] {
			if op.Op == From {
				Ax, _ := vals[op.A+".x"]
				Ay, _ := vals[op.A+".y"]
				solver.Assert(z3.Eq(z3.Add(lit(op.X), Ax), Tx))
				solver.Assert(z3.Eq(z3.Add(lit(op.Y), Ay), Ty))
				fmt.Printf("(assert (= %s.x (+ %d %s.x)))\n", vn, op.X, op.A)
				fmt.Printf("(assert (= %s.y (+ %d %s.y)))\n", vn, op.Y, op.A)
			}
			if op.Op == At {
				solver.Assert(z3.Eq(Tx, lit(op.X)))
				solver.Assert(z3.Eq(Ty, lit(op.Y)))
				fmt.Printf("(assert (= %s.x %d))\n", vn, op.X)
				fmt.Printf("(assert (= %s.y %d))\n", vn, op.Y)
			}
			if op.Op == Between {
				Ax, _ := vals[op.A+".x"]
				Ay, _ := vals[op.A+".y"]
				Bx, _ := vals[op.B+".x"]
				By, _ := vals[op.B+".y"]
				solver.Assert(z3.Eq(z3.Add(Ax, Bx), z3.Mul(Tx, lit(2))))
				solver.Assert(z3.Eq(z3.Add(Ay, By), z3.Mul(Ty, lit(2))))
				fmt.Printf("(assert (= (* 2 %s.x) (+ %s.x %s.x)))\n", vn, op.A, op.B)
				fmt.Printf("(assert (= (* 2 %s.y) (+ %s.y %s.y)))\n", vn, op.A, op.B)
			}
			if op.Op == EdgeOfBetween {
				Ax, _ := vals[op.A+".x"]
				Ay, _ := vals[op.A+".y"]
				Bx, _ := vals[op.B+".x"]
				By, _ := vals[op.B+".y"]
				solver.Assert(z3.Eq(z3.Add(Tx, Bx), z3.Mul(Ax, lit(2))))
				solver.Assert(z3.Eq(z3.Add(Ty, By), z3.Mul(Ay, lit(2))))
				fmt.Printf("(assert (= (* 2 %s.x) (+ %s.x %s.x)))\n", op.A, vn, op.B)
				fmt.Printf("(assert (= (* 2 %s.y) (+ %s.y %s.y)))\n", op.A, vn, op.B)
			}
		}
	}
	sat, err := solver.Check()
	if err != nil {
		fmt.Printf("Solver error: %s\n", err.Error())
	}
	if sat != z3.Sat {
		fmt.Printf("No real solution found")
	}
	model := solver.Model()
	Tx, _ := vals["X.x"]
	Ty, _ := vals["X.y"]
	xVal, _ := model.Eval(Tx, true).AsInt64()
	yVal, _ := model.Eval(Ty, true).AsInt64()
	fmt.Printf("Res : %d,%d\n", int(xVal), int(yVal))
}
func readinstructions(filename string) (*Instructions, error) {
	file, err := os.Open(filename)
	if err != nil {
		return nil, err
	}
	res := Instructions{
		Pos:     map[string]Coords{},
		All:     map[string][]Instruction{},
		Visited: map[string]bool{},
		Unknown: map[string]bool{},
	}
	defer file.Close()
	scanner := bufio.NewScanner(file)
	for scanner.Scan() {
		i, err := Parse(scanner.Text())
		if err != nil {
			return nil, err
		}
		res.Add(i)
		if i.Op == From {
			ir := Instruction{Op: From, A: i.Name, Name: i.A, X: -i.X, Y: -i.Y}
			res.Add(ir)
		}
		if i.Op == Between {
			irA := Instruction{Op: EdgeOfBetween, Name: i.A, A: i.Name, B: i.B}
			res.Add(irA)
			irB := Instruction{Op: EdgeOfBetween, Name: i.B, A: i.Name, B: i.A}
			res.Add(irB)
		}
	}
	return &res, nil
}

func main() {
	ins, err := readinstructions("input.txt")
	if err != nil {
		fmt.Printf("Error: %s", err.Error())
		return
	}
	res, err := ins.Resolve("SHOVEL")
	if err != nil {
		fmt.Printf("Error: %s", err.Error())
		return
	}
	fmt.Printf("Success part1: %v", res)
	ins.DoZ3()
	/*
	   ins.Boil()
	   l := len(ins.Unknown)

	   	for i:= range l*10 {
	   		res, err = ins.Resolve("X")
	   		if err != nil {
	   			//fmt.Printf("[%d] Error: %s\n", i, err.Error())
	   			fmt.Printf(".")
	   		} else {
	   			fmt.Printf("\n[%d] Result: %v\n", i, res)
	   		}
	   		ins.Pos = map[string]Coords{}
	   		ins.Visited = map[string]bool{}
	   		ins.Boil()
	   		j := 0
	   		for k, _:= range ins.Unknown {
	   			j ++
	   			if k != "X" {
	   				ins.Pos[k] = Coords{X: 0, Y:0}
	   			}
	   			if j > i/10 {
	   				break
	   			}
	   		}
	   		ins.Boil()
	   	}

	   fmt.Printf("Success part2: %v", res)
	*/
}
