JUNIT_VERSION=6.1.3

all: day10/Main.class day10/Map.class day10/Point.class day10/State.class
	java day10/Main
day10/Main.class: day10/Main.java
	javac day10/Main.java
day10/Map.class: day10/Map.java
	javac day10/Map.java	
day10/Point.class: day10/Point.java
	javac day10/Point.java	
day10/State.class: day10/State.java
	javac day10/State.java

day10/MapTest.class: day10/MapTest.java day10/Map.java

test: day10/MapTest.class junit-platform-console-standalone.jar 
	javac -cp junit-platform-console-standalone.jar -d out $$(find day10 -name '*.java')
	java -jar junit-platform-console-standalone.jar execute --class-path out --scan-class-path


junit-platform-console-standalone.jar: 
	curl -L -o junit-platform-console-standalone.jar "https://repo1.maven.org/maven2/org/junit/platform/junit-platform-console-standalone/${JUNIT_VERSION}/junit-platform-console-standalone-${JUNIT_VERSION}.jar"	
