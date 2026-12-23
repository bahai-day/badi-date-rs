<?xml version="1.0" encoding="UTF-8"?>
<!-- Two administrative units in the shape of Ordnance Survey's
     Boundary-Line INSPIRE GML; made up for the tests. -->
<base:SpatialDataSet xmlns:gn="http://inspire.ec.europa.eu/schemas/gn/4.0" xmlns:base="http://inspire.ec.europa.eu/schemas/base/3.3" xmlns:gml="http://www.opengis.net/gml/3.2" xmlns:au="http://inspire.ec.europa.eu/schemas/au/4.0">
	<base:member>
		<au:AdministrativeUnit gml:id="a">
			<au:geometry>
				<gml:MultiSurface gml:id="a-0" srsName="urn:ogc:def:crs:EPSG::27700" srsDimension="2">
					<gml:surfaceMember>
						<gml:Surface gml:id="a-1">
							<gml:patches>
								<gml:PolygonPatch>
									<gml:exterior>
										<gml:LinearRing>
											<gml:posList>0 0 10 0 10 10 0 10 0 0</gml:posList>
										</gml:LinearRing>
									</gml:exterior>
								</gml:PolygonPatch>
							</gml:patches>
						</gml:Surface>
					</gml:surfaceMember>
				</gml:MultiSurface>
			</au:geometry>
			<au:name>
				<gn:GeographicalName>
					<gn:spelling>
						<gn:SpellingOfName>
							<gn:text>Orkney Islands</gn:text>
						</gn:SpellingOfName>
					</gn:spelling>
				</gn:GeographicalName>
			</au:name>
		</au:AdministrativeUnit>
	</base:member>
	<base:member>
		<au:AdministrativeUnit gml:id="b">
			<au:geometry>
				<gml:MultiSurface gml:id="b-0" srsName="urn:ogc:def:crs:EPSG::27700" srsDimension="2">
					<gml:surfaceMember>
						<gml:Surface gml:id="b-1">
							<gml:patches>
								<gml:PolygonPatch>
									<gml:exterior>
										<gml:LinearRing>
											<gml:posList>100 100 200 100 200 200 100 200 100 100</gml:posList>
										</gml:LinearRing>
									</gml:exterior>
									<gml:interior>
										<gml:LinearRing>
											<gml:posList>120 120 130 120 130 130 120 120</gml:posList>
										</gml:LinearRing>
									</gml:interior>
								</gml:PolygonPatch>
							</gml:patches>
						</gml:Surface>
					</gml:surfaceMember>
					<gml:surfaceMember>
						<gml:Surface gml:id="b-2">
							<gml:patches>
								<gml:PolygonPatch>
									<gml:exterior>
										<gml:LinearRing>
											<gml:posList>300 300 301 300 301 301 300 300</gml:posList>
										</gml:LinearRing>
									</gml:exterior>
								</gml:PolygonPatch>
							</gml:patches>
						</gml:Surface>
					</gml:surfaceMember>
				</gml:MultiSurface>
			</au:geometry>
			<au:name>
				<gn:GeographicalName>
					<gn:spelling>
						<gn:SpellingOfName>
							<gn:text>Shetland Islands</gn:text>
						</gn:SpellingOfName>
					</gn:spelling>
				</gn:GeographicalName>
			</au:name>
		</au:AdministrativeUnit>
	</base:member>
</base:SpatialDataSet>
