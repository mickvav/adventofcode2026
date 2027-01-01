package day10;
import static org.junit.jupiter.api.Assertions.*;
import org.junit.jupiter.api.Test;
import java.util.List;
import java.util.Iterator;
import java.util.HashSet;

class MapTest {

	@Test
	void testHasFinalState() {
		Map m = new Map(List.of("#######",
                                        "#@S#@S#",
                                        "#######"));
		State s = new State(List.of(new Point(1,2), new Point(1,5)), 3, 7);
		HashSet<State> hs = new HashSet();
		hs.add(s);
		boolean res = m.HasFinalState(hs);
		assertEquals(res, true);

	}

	@Test
	void testReal() {
		Map m = new Map(List.of(
"#########################################################################",
"#@....#@#.#.#@....#@#...#@....#@....#@....#@#...#@....#@....#@..#.#@..#.#",
"#####.#.#.#.#####.#.#.###.###.#.###.#.###.#.#.#.#.###.###.#.###.#.#.#.#.#",
"#.....#.#...#.....#...#.#.#.#.#...#.#.#.#.#.#.#.#...#.#...#.#...#.#.#...#",
"#####.#.###.#.#####.###.#.#.#.#####.###.#.#.###.###.###.###.#.###.#####.#",
"#....S#....S#....S#....S#.#..S#....S#....S#....S#....S#.#..S#....S#....S#",
"#########################################################################"));
		State s = m.InitialState();
		s.Print();
		List<Point> s2p = s.points();
		Iterator<Point> pi = s2p.iterator();
		while(pi.hasNext()) {
			Point p = pi.next();
			System.out.printf("row,col: %d %d%n", p.row(), p.col());
			assertEquals( (p.col() > 80 || p.row() > 80), false);
		};	
	}		


}
