package day10;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.ArrayList;

public class Main{
    public static void main(String[] args){
	try {
	List<String> lines = Files.readAllLines(Path.of("input.txt"), StandardCharsets.UTF_8);
	int start = 0;
	List<Map> maps = new ArrayList<>();
	int nmap = 0;
	long result = 1;
	long result2 = 1;
	lines.add("");
	for (int row = 0; row < lines.size(); row++) {
		if (lines.get(row).equals("")) {
        		System.out.println("!!");
			Map nm = new Map(lines.subList(start, row));
			maps.add(nm);
			start=row+1;
			nm.Print();
			long m = nm.Metric();
			long m2 = nm.Metric2();
			System.out.printf("%d%n", m);
			result = result*m;
			result2 = result2*m2;
			nmap = nmap + 1;		
		};
	};
	System.out.printf("Result part 1: %d%n", result);
	System.out.printf("Result part 2: %d%n", result2);
	} 
	catch (IOException e) {
		System.out.println("Something went wrong.");
	}
    }
}
